@echo off
setlocal EnableExtensions

rem realityscan-export.cmd -- RealityScan headless run for one scan folder (M7a).
rem
rem   realityscan-export.cmd <scan-folder>
rem
rem The folder holds photos\ (in), mesh\ (out) and meta.json with the scale record
rem (docs/usage-realityscan.md). RealityScan.exe comes from REALITYSCAN_EXE when set,
rem otherwise from the standard Epic Games install folders. A \\... path (the WSL scan
rem folder seen through \\wsl.localhost) is mirrored to %LOCALAPPDATA%\sporvaerk\scans\
rem <name>: RealityScan runs on that local copy, mesh\ and scan.rsproj are copied back
rem and the copy removed. A drive path (C:\...) runs in place. Console-suppression flags
rem are deliberately absent: measured on RealityScan 2.2.0.119430 they abort the process
rem with 0x80070057 before any command runs.

set "SCAN=%~1"
if "%SCAN%"=="" (
  echo realityscan-export: usage: %~nx0 ^<scan-folder^> 1>&2
  exit /b 2
)
if "%SCAN:~-1%"=="\" set "SCAN=%SCAN:~0,-1%"
if not exist "%SCAN%\photos\" (
  echo realityscan-export: %SCAN%\photos does not exist 1>&2
  exit /b 2
)

set "RS=%REALITYSCAN_EXE%"
if not defined RS if exist "%ProgramFiles%\Epic Games\RealityScan\RealityScan.exe" set "RS=%ProgramFiles%\Epic Games\RealityScan\RealityScan.exe"
if not defined RS if exist "%ProgramFiles%\Epic Games\RealityScan_2.2\RealityScan.exe" set "RS=%ProgramFiles%\Epic Games\RealityScan_2.2\RealityScan.exe"
if not defined RS if exist "%USERPROFILE%\Epic Games\RealityScan_2.2\RealityScan.exe" set "RS=%USERPROFILE%\Epic Games\RealityScan_2.2\RealityScan.exe"
if not defined RS if exist "%USERPROFILE%\Epic Games\RealityScan\RealityScan.exe" set "RS=%USERPROFILE%\Epic Games\RealityScan\RealityScan.exe"
if not defined RS (
  echo realityscan-export: RealityScan.exe not found; set REALITYSCAN_EXE 1>&2
  exit /b 2
)

for %%I in ("%SCAN%") do set "NAME=%%~nxI"
set "STAGE=%LOCALAPPDATA%\sporvaerk\scans\%NAME%"
set "STAGED="
set "WORK=%SCAN%"
if "%SCAN:~0,2%"=="\\" (
  echo realityscan-export: staging %SCAN% to %STAGE% 1>&2
  if exist "%STAGE%" rmdir /S /Q "%STAGE%"
  mkdir "%STAGE%\photos"
  robocopy "%SCAN%\photos" "%STAGE%\photos" /E /NFL /NDL /NJH /NJS /NP >nul
  if errorlevel 8 (
    echo realityscan-export: could not copy the photos to %STAGE% 1>&2
    exit /b 1
  )
  set "WORK=%STAGE%"
  set "STAGED=1"
)

if not exist "%WORK%\mesh" mkdir "%WORK%\mesh"

rem -exportModel takes the model name, the output file and optionally the params XML; the
rem params file beside this script is the OBJ/ASCII profile, without it RealityScan uses
rem the current export settings.
set "PARAMS=%~dp0realityscan-export.obj.xml"
if defined PARAMS if not exist "%PARAMS%" set "PARAMS="

if defined PARAMS (
  call "%RS%" -headless -set appQuitOnError=true -newScene -addFolder "%WORK%\photos" -align -selectMaximalComponent -setReconstructionRegionAuto -calculateNormalModel -exportModel "Model 1" "%WORK%\mesh\model.obj" "%PARAMS%" -save "%WORK%\scan.rsproj" -quit
) else (
  call "%RS%" -headless -set appQuitOnError=true -newScene -addFolder "%WORK%\photos" -align -selectMaximalComponent -setReconstructionRegionAuto -calculateNormalModel -exportModel "Model 1" "%WORK%\mesh\model.obj" -save "%WORK%\scan.rsproj" -quit
)
if errorlevel 1 (
  echo realityscan-export: RealityScan failed 1>&2
  exit /b 1
)
if not exist "%WORK%\mesh\model.obj" (
  echo realityscan-export: no mesh at %WORK%\mesh\model.obj 1>&2
  exit /b 1
)

if defined STAGED (
  if not exist "%SCAN%\mesh" mkdir "%SCAN%\mesh"
  xcopy /E /I /Y /Q "%WORK%\mesh" "%SCAN%\mesh" >nul
  if exist "%WORK%\scan.rsproj" copy /Y "%WORK%\scan.rsproj" "%SCAN%\scan.rsproj" >nul
  rmdir /S /Q "%STAGE%"
  echo realityscan-export: removed staging %STAGE% 1>&2
)
echo realityscan-export: wrote %SCAN%\mesh\model.obj
exit /b 0
