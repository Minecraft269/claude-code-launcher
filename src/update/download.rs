//! 分段多线程下载: Range 请求 + 动态分块 + 进度监控 + 停滞检测。

use crate::config::UpdateConfig;
use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// 下载进度事件。
#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    pub speed_bytes_per_sec: f64,
    pub eta_secs: f64,
    pub active_threads: usize,
    pub percent: f64,
}

/// 探测服务器是否支持 Range, 并获取文件总大小。
///
/// 发送 `Range: bytes=0-0` 请求, 期望 HTTP 206 和 Content-Range 头。
async fn probe_range(client: &reqwest::Client, url: &str, timeout: Duration) -> Result<u64> {
    let resp = client
        .get(url)
        .header("Range", "bytes=0-0")
        .timeout(timeout)
        .send()
        .await
        .context("range probe request")?;
    let status = resp.status();
    if status != reqwest::StatusCode::PARTIAL_CONTENT {
        anyhow::bail!("服务器不支持 Range 分块 (HTTP {status})");
    }
    let total = resp
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok())
        .and_then(parse_content_range_total)
        .context("无法从 Content-Range 解析总大小")?;
    if total == 0 {
        anyhow::bail!("无法获取文件大小");
    }
    Ok(total)
}

/// 从 `bytes 0-0/12345` 解析总大小。
fn parse_content_range_total(value: &str) -> Option<u64> {
    value.rsplit('/').next()?.trim().parse().ok()
}

/// 执行分段多线程下载。
///
/// - 探测 Range → 按 `max_threads` 动态分块
/// - 每块独立下载到 `{output}.part{N}`, 带重试
/// - 监控循环: 速度 / ETA / 停滞检测 / 总超时
/// - 合并分块 → 校验总大小
pub async fn segmented_download(
    url: &str,
    output: &Path,
    config: &UpdateConfig,
    mut progress_tx: Option<mpsc::Sender<DownloadProgress>>,
) -> Result<()> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(config.connect_timeout_secs.max(1)))
        .user_agent("cc-launcher/0.1")
        .build()
        .context("build http client")?;

    // Phase 1: Range 探测
    let total =
        probe_range(&client, url, Duration::from_secs(config.connect_timeout_secs.max(1))).await?;

    // Phase 2: 动态分块
    let threads = config.max_threads.max(1);
    let chunk_size = total.div_ceil(threads as u64).max(1);
    let chunks: Vec<(u64, u64, usize)> = (0..threads)
        .filter_map(|i| {
            let start = (i as u64) * chunk_size;
            if start >= total {
                return None;
            }
            let end = (start + chunk_size - 1).min(total - 1);
            Some((start, end, i))
        })
        .collect();

    // Phase 3: 并发下载每个分块
    let url = Arc::new(url.to_string());
    let client = Arc::new(client);
    let output = Arc::new(output.to_path_buf());

    let handles: Vec<_> = chunks
        .iter()
        .map(|(start, end, idx)| {
            let client = Arc::clone(&client);
            let url = Arc::clone(&url);
            let output = Arc::clone(&output);
            let (s, e) = (*start, *end);
            let idx = *idx;
            let retries = config.retry_count.max(1);
            tokio::spawn(
                async move { download_chunk(&client, &url, &output, s, e, idx, retries).await },
            )
        })
        .collect();

    // Phase 4: 监控循环
    let start = Instant::now();
    let mut last_bytes: u64 = 0;
    let mut last_time = start;
    let mut stall_start: Option<Instant> = None;
    let mut timed_out = false;

    loop {
        tokio::time::sleep(Duration::from_millis(250)).await;

        let done = sum_part_files(output.as_ref(), chunks.len()).unwrap_or(0);
        let now = Instant::now();
        let elapsed = now.duration_since(start).as_secs_f64();
        let delta = now.duration_since(last_time).as_secs_f64().max(0.001);
        let speed = ((done.saturating_sub(last_bytes)) as f64) / delta;
        let avg_speed = if elapsed > 0.0 { done as f64 / elapsed } else { 0.0 };
        let percent = (done as f64 * 100.0 / total as f64).min(100.0);
        let eta = if speed > 0.5 && done < total { (total - done) as f64 / speed } else { 0.0 };

        if let Some(tx) = &mut progress_tx {
            let evt = DownloadProgress {
                bytes_downloaded: done,
                total_bytes: total,
                speed_bytes_per_sec: avg_speed,
                eta_secs: eta,
                active_threads: chunks.len(),
                percent,
            };
            let _ = tx.send(evt).await;
        }

        // 停滞检测
        if done > last_bytes {
            stall_start = None;
        } else if stall_start.is_none() {
            stall_start = Some(now);
        } else if stall_start.unwrap().elapsed() > Duration::from_secs(config.stall_timeout_secs) {
            timed_out = true;
            break;
        }

        // 总超时
        if elapsed > config.total_timeout_secs as f64 {
            timed_out = true;
            break;
        }

        // 全部完成
        let all_done = chunks.iter().all(|(_, _, i)| {
            let p = output.with_extension(format!("part{i}"));
            p.exists() && p.metadata().map(|m| m.len() > 0).unwrap_or(false)
        });
        if all_done && done >= total {
            break;
        }

        last_bytes = done;
        last_time = now;
    }

    if timed_out {
        anyhow::bail!("下载超时 (总时长 > {}s)", config.total_timeout_secs);
    }

    // Phase 5: 收集分块结果
    for h in handles {
        h.await.context("await chunk task")?.context("chunk download failed")?;
    }

    // Phase 6: 合并分块
    merge_chunks(output.as_ref(), chunks.len())?;

    // Phase 7: 大小校验
    let final_len = std::fs::metadata(output.as_ref()).map(|m| m.len()).unwrap_or(0);
    if final_len != total {
        anyhow::bail!("文件大小不符: 期望 {total}, 实际 {final_len}");
    }
    Ok(())
}

/// 下载单个分块到 `{output}.part{idx}`。
async fn download_chunk(
    client: &reqwest::Client,
    url: &str,
    output: &Path,
    start: u64,
    end: u64,
    idx: usize,
    retries: u32,
) -> Result<()> {
    let part_path = output.with_extension(format!("part{idx}"));
    let range = format!("bytes={start}-{end}");
    let mut last_err: Option<anyhow::Error> = None;

    for attempt in 0..retries {
        match fetch_chunk_once(client, url, &range, &part_path).await {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if attempt + 1 < retries {
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }
            }
        }
    }
    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("分块 {idx} 下载失败")))
}

/// 单次请求下载分块内容到文件。
async fn fetch_chunk_once(
    client: &reqwest::Client,
    url: &str,
    range: &str,
    part_path: &Path,
) -> Result<()> {
    let resp = client.get(url).header("Range", range).send().await.context("chunk request")?;
    let status = resp.status();
    if !status.is_success() && status != reqwest::StatusCode::PARTIAL_CONTENT {
        anyhow::bail!("chunk HTTP {status}");
    }
    let bytes = resp.bytes().await.context("read chunk body")?;
    let mut f = std::fs::File::create(part_path).context("create part file")?;
    f.write_all(&bytes).context("write part file")?;
    Ok(())
}

/// 汇总所有分块文件的大小。
fn sum_part_files(output: &Path, count: usize) -> Option<u64> {
    let mut total = 0u64;
    for i in 0..count {
        let p = output.with_extension(format!("part{i}"));
        let len = std::fs::metadata(&p).ok()?.len();
        total += len;
    }
    Some(total)
}

/// 按顺序合并分块到最终文件, 并删除分块。
fn merge_chunks(output: &Path, count: usize) -> Result<()> {
    let mut final_f = std::fs::File::create(output).context("create final file")?;
    for i in 0..count {
        let p = output.with_extension(format!("part{i}"));
        let data = std::fs::read(&p).with_context(|| format!("read part{i}"))?;
        final_f.write_all(&data).context("write to final file")?;
        let _ = std::fs::remove_file(&p);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_content_range() {
        assert_eq!(parse_content_range_total("bytes 0-0/12345"), Some(12345));
        assert_eq!(parse_content_range_total("bytes 0-0/0"), Some(0));
        assert_eq!(parse_content_range_total("garbage"), None);
    }

    #[test]
    fn chunk_splitting_math() {
        let total = 100u64;
        let threads = 8usize;
        let cs = total.div_ceil(threads as u64).max(1);
        let chunks: Vec<(u64, u64)> = (0..threads)
            .filter_map(|i| {
                let s = (i as u64) * cs;
                if s >= total {
                    return None;
                }
                Some((s, (s + cs - 1).min(total - 1)))
            })
            .collect();
        assert_eq!(chunks[0].0, 0);
        assert_eq!(chunks.last().unwrap().1, total - 1);
        for w in chunks.windows(2) {
            assert_eq!(w[0].1 + 1, w[1].0);
        }
    }
}
