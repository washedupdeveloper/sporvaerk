@echo off
setlocal EnableExtensions

rem realityscan-export.cmd -- RealityScan headless run for one scan folder (M7a).
rem
rem   realityscan-export.cmd <scan-folder>
rem
rem The folder holds photos\ (in), mesh\ (out) and meta.json with the scale record; the
rem contract docs/usage-realityscan.md. RealityScan.exe comes from REALITYSCAN_EXE when set,
rem otherwise from the standard Epic Games install folders. Console-suppression flags are
rem deliberately absent: measured on RealityScan 2.2.0.119430 they abort the process with
rem 0x80070057 before any command runs (docs/usage-realityscan.md names them).

set "SCAN=%~1"
if "%SCAN%"=="" (
  echo realityscan-export: usage: %~nx0 ^<scan-folder^> 1>&2
  exit /b 2
)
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

if not exist "%SCAN%\mesh" mkdir "%SCAN%\mesh"

rem -exportModel takes the model name, the output file and optionally the params XML; the
rem params file beside this script is the OBJ/ASCII profile, without it RealityScan uses the
rem current export settings.
set "PARAMS=%~dp0realityscan-export.obj.xml"
if defined PARAMS if not exist "%PARAMS%" set "PARAMS="

if defined PARAMS (
  "%RS%" -headless -set appQuitOnError=true -newScene -addFolder "%SCAN%\photos" -align -selectMaximalComponent -setReconstructionRegionAuto -calculateNormalModel -exportModel "Model 1" "%SCAN%\mesh\model.obj" "%PARAMS%" -save "%SCAN%\scan.rsproj" -quit
) else (
  "%RS%" -headless -set appQuitOnError=true -newScene -addFolder "%SCAN%\photos" -align -selectMaximalComponent -setReconstructionRegionAuto -calculateNormalModel -exportModel "Model 1" "%SCAN%\mesh\model.obj" -save "%SCAN%\scan.rsproj" -quit
)
if errorlevel 1 (
  echo realityscan-export: RealityScan exited with %ERRORLEVEL% 1>&2
  exit /b 1
)
if not exist "%SCAN%\mesh\model.obj" (
  echo realityscan-export: no mesh at %SCAN%\mesh\model.obj 1>&2
  exit /b 1
)
echo realityscan-export: wrote %SCAN%\mesh\model.obj
exit /b 0
