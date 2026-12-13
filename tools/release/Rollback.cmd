@echo off
setlocal
title Moonveil Rollback
set "runner=%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe"
if exist "%ProgramFiles%\PowerShell\7\pwsh.exe" set "runner=%ProgramFiles%\PowerShell\7\pwsh.exe"
set "policy="
rem Keep any configured policy. Only an unconfigured local shell uses the
rem process-only RemoteSigned default. No registry or user policy changes.
"%runner%" -NoLogo -NoProfile -NonInteractive -Command "if (@(Get-ExecutionPolicy -List | Where-Object ExecutionPolicy -ne Undefined).Count -eq 0) { exit 3 }"
if "%errorlevel%"=="3" set "policy=-ExecutionPolicy RemoteSigned"
"%runner%" -NoLogo -NoProfile %policy% -File "%~dp0Setup.ps1" -Action Rollback
set "result=%errorlevel%"
echo.
pause
exit /b %result%
