@echo off
rem bfs for Windows: see bfs.ps1 next to this file.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bfs.ps1" %*
exit /b %ERRORLEVEL%
