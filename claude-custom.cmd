@echo off
setlocal
::=============================================================================
:: Claude Code Custom Launcher (Python rewrite v2.0)
::=============================================================================

set "SCRIPT_DIR=%~dp0"

:: Check Python
where python >nul 2>nul
if %ERRORLEVEL% NEQ 0 (
    echo [ERROR] Python 3.10+ required. Download: https://www.python.org/
    exit /b 1
)

:: Prepend script dir to PYTHONPATH so "python -m claude_custom" works
set "PYTHONPATH=%SCRIPT_DIR%;%PYTHONPATH%"

python -m claude_custom %*
if %ERRORLEVEL% NEQ 0 (
    if %ERRORLEVEL% EQU 1 (
        python -c "import claude_custom" >nul 2>&1
        if errorlevel 1 (
            echo [ERROR] Cannot find claude_custom module.
            echo   SCRIPT_DIR=%SCRIPT_DIR%
            echo   Check: pip install -r "%SCRIPT_DIR%requirements.txt"
        )
    )
)

endlocal & exit /b %ERRORLEVEL%
