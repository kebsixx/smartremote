@echo off
setlocal
set LNK=%APPDATA%\Microsoft\Windows\Start Menu\Programs\SmartRemote Plus.lnk
set DIR=%LOCALAPPDATA%\SmartRemotePlus
if exist "%LNK%" (echo LNK_OK) else (echo LNK_MISSING)
if exist "%DIR%\SmartRemotePlus.exe" (echo EXE_OK) else (echo EXE_MISSING)
if exist "%DIR%\Uninstall.exe" (echo UNINST_OK) else (echo UNINST_MISSING)
"%DIR%\SmartRemotePlus.exe" --screenshot "%~dp0shots\installed.png"
echo SHOT_EXIT=%errorlevel%
if exist "%~dp0shots\installed.png" (echo SHOT_OK) else (echo SHOT_MISSING)
