@echo off
rem The launcher: a text window to set the start of the game (scripts\launch.ps1).
pwsh -NoProfile -File "%~dp0launch.ps1" %*
