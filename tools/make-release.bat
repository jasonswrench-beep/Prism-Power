@echo off
rem Double-click to make the signed installer. Nothing is published: the last lines say how to do that.
cd /d "%~dp0.."
python tools\release.py build --sign
echo.
pause
