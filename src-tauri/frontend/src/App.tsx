import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface Status {
  version: string;
  backend: string;
  binary_ok: boolean;
  config_valid: boolean;
}

type TabKey =
  | "dashboard"
  | "launch"
  | "env"
  | "plugins"
  | "skills"
  | "diagnostics"
  | "settings";

const TABS: { key: TabKey; label: string }[] = [
  { key: "dashboard", label: "概览" },
  { key: "launch", label: "启动" },
  { key: "env", label: "环境变量" },
  { key: "plugins", label: "插件" },
  { key: "skills", label: "Skills" },
  { key: "diagnostics", label: "诊断" },
  { key: "settings", label: "设置" },
];

export default function App() {
  const [tab, setTab] = useState<TabKey>("dashboard");
  const [status, setStatus] = useState<Status | null>(null);
  const [envVars, setEnvVars] = useState<[string, string][]>([]);
  const [config, setConfig] = useState("");
  const [logs, setLogs] = useState<string[]>([]);

  const refresh = async () => {
    try {
      const s = await invoke<Status>("get_status");
      setStatus(s);
      const e = await invoke<[string, string][]>("get_env_vars");
      setEnvVars(e);
      const c = await invoke<string>("get_config");
      setConfig(c);
      const l = await invoke<string[]>("load_logs", { lines: 100 });
      setLogs(l);
    } catch (err) {
      console.error(err);
    }
  };

  useEffect(() => {
    refresh();
  }, []);

  return (
    <div className="flex h-screen bg-zinc-950 text-zinc-100">
      <aside className="w-48 border-r border-zinc-800 p-4 space-y-1">
        <h1 className="text-lg font-bold mb-4 text-zinc-50">CC Launcher</h1>
        {TABS.map((t) => (
          <button
            key={t.key}
            onClick={() => setTab(t.key)}
            className={`w-full text-left px-3 py-2 rounded-md transition-colors ${
              tab === t.key
                ? "bg-zinc-800 text-white"
                : "text-zinc-400 hover:bg-zinc-900 hover:text-zinc-200"
            }`}
          >
            {t.label}
          </button>
        ))}
        <button
          onClick={refresh}
          className="w-full mt-6 px-3 py-2 rounded-md bg-zinc-800 hover:bg-zinc-700 text-zinc-200"
        >
          刷新
        </button>
      </aside>

      <main className="flex-1 overflow-auto p-6">
        {tab === "dashboard" && <Dashboard status={status} />}
        {tab === "launch" && <Launch />}
        {tab === "env" && <Env envVars={envVars} />}
        {tab === "plugins" && <Plugins />}
        {tab === "skills" && <Skills />}
        {tab === "diagnostics" && <Diagnostics status={status} config={config} logs={logs} />}
        {tab === "settings" && <Settings config={config} />}
      </main>
    </div>
  );
}

function Card({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="bg-zinc-900 rounded-lg p-4 border border-zinc-800">
      <h2 className="font-semibold mb-2 text-zinc-300">{title}</h2>
      {children}
    </div>
  );
}

function Dashboard({ status }: { status: Status | null }) {
  if (!status) return <p>加载中...</p>;
  return (
    <div className="grid grid-cols-3 gap-4">
      <Card title="版本">
        <p className="text-2xl">{status.version}</p>
      </Card>
      <Card title="后端">
        <p className="text-2xl">{status.backend}</p>
      </Card>
      <Card title="二进制状态">
        <p className={`text-2xl ${status.binary_ok ? "text-emerald-400" : "text-red-400"}`}>
          {status.binary_ok ? "正常" : "异常"}
        </p>
      </Card>
      <Card title="配置校验">
        <p className={`text-2xl ${status.config_valid ? "text-emerald-400" : "text-red-400"}`}>
          {status.config_valid ? "通过" : "失败"}
        </p>
      </Card>
    </div>
  );
}

function Launch() {
  return (
    <div className="max-w-lg space-y-4">
      <Card title="快速启动">
        <p className="text-sm text-zinc-400 mb-4">
          在终端运行 <code className="text-zinc-200">cc-launcher</code> 启动 Claude Code。
        </p>
        <p className="text-sm text-zinc-400">
          独立窗口: <code className="text-zinc-200">cc-launcher --separate-window</code>
        </p>
      </Card>
    </div>
  );
}

function Env({ envVars }: { envVars: [string, string][] }) {
  return (
    <Card title="环境变量">
      <table className="w-full text-sm">
        <thead>
          <tr className="text-left text-zinc-500">
            <th className="pb-2">变量</th>
            <th className="pb-2">值</th>
          </tr>
        </thead>
        <tbody>
          {envVars.map(([k, v]) => (
            <tr key={k} className="border-t border-zinc-800">
              <td className="py-1 font-mono">{k}</td>
              <td className="py-1 font-mono text-zinc-400">
                {k.includes("KEY") || k.includes("TOKEN") ? "***" : v}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </Card>
  );
}

function Plugins() {
  return (
    <Card title="插件">
      <p className="text-sm text-zinc-400">
        插件管理通过 CLI 完成: <code className="text-zinc-200">cc-launcher check</code> /{" "}
        <code className="text-zinc-200">cc-launcher repair</code>
      </p>
    </Card>
  );
}

function Skills() {
  return (
    <Card title="Skills">
      <p className="text-sm text-zinc-400">
        Skills 为本地文件, 通过 <code className="text-zinc-200">cc-launcher check</code> 查看完整性。
      </p>
    </Card>
  );
}

function Diagnostics({
  status,
  config,
  logs,
}: {
  status: Status | null;
  config: string;
  logs: string[];
}) {
  return (
    <div className="space-y-4">
      <Card title="状态">
        <pre className="text-xs font-mono">{JSON.stringify(status, null, 2)}</pre>
      </Card>
      <Card title="最近日志">
        <pre className="text-xs font-mono overflow-auto max-h-64">
          {logs.join("\n") || "暂无日志"}
        </pre>
      </Card>
      <Card title="原始配置">
        <pre className="text-xs font-mono overflow-auto max-h-64">{config}</pre>
      </Card>
    </div>
  );
}

function Settings({ config }: { config: string }) {
  return (
    <Card title="配置">
      <p className="text-sm text-zinc-400 mb-2">
        配置文件位于 <code className="text-zinc-200">config/config.toml</code>{" "}
        (首次运行自动生成模板)。
      </p>
      <pre className="text-xs font-mono overflow-auto max-h-96">{config}</pre>
    </Card>
  );
}
