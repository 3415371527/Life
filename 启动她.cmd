@echo off
title Cyber-Life AYANE Launcher
rem ============================================================
rem  Autostart entry: start Minecraft server -> open observatory -> spawn AYANE body
rem  Position/inventory/health persist in the server world; needs/emotion persist in her-state.json
rem ============================================================

set "JAVA=%APPDATA%\.minecraft\runtime\java-runtime-beta\bin\java.exe"
set "NODE=D:\game\game\Life\minecraft\node\node-v24.21.0-win-x64\node.exe"
set "SRV=D:\game\game\Life\minecraft\server"
set "BOT=D:\game\game\Life\minecraft\bot\her.js"
set "OBS=D:\game\game\Life\web\desktop\target\release\observatory.exe"

echo [Launcher] 1/3 starting Minecraft server (vanilla 1.20.1)...
start "AYANE-Server" /min /D "%SRV%" "%JAVA%" -Xmx2G -Xms1G -jar "%SRV%\server.jar" nogui

echo [Launcher] 2/3 opening observatory...
start "" "%OBS%"

echo [Launcher] waiting for server to be ready (20s)...
%SystemRoot%\System32\timeout.exe /t 20 /nobreak >nul

echo [Launcher] 3/3 spawning AYANE body (guard loop, auto-reconnect)...
:botloop
start "AYANE-Bot" /min /D "%SRV%" /wait "%NODE%" "%BOT%"
echo [Launcher] AYANE body exited, restarting in 3s...
%SystemRoot%\System32\timeout.exe /t 3 /nobreak >nul
goto botloop
