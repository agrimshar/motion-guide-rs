@echo off
setlocal
pushd "%~dp0" || exit /b 1
echo C++ Motion Guide - local sample
echo This will check your tools, build the supplied source and render a four-second MP4.
echo It installs nothing and uses no generation credits.
echo.
set "PYRUN=py -3"
py -3 -V >nul 2>&1
if not errorlevel 1 goto run
set "PYRUN=python"
python -V >nul 2>&1
if not errorlevel 1 goto run
echo Python was not found. Install Python 3 for Windows, then reopen this file.
goto fail

:run
%PYRUN% doctor.py
if errorlevel 1 goto fail
%PYRUN% guide.py starter
if errorlevel 1 goto fail
echo.
echo Success. Play renders\starter\starter-guide.mp4 to see two camera angles.
echo See README.md for your first film. Use PROMPT.txt with your coding assistant.
if not "%~1"=="--quiet" pause
popd
exit /b 0

:fail
echo.
echo Follow the setup instructions in README.md and try again.
if not "%~1"=="--quiet" pause
popd
exit /b 1
