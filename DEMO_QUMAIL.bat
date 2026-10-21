@echo off
setlocal EnableExtensions
cd /d "%~dp0"

set "ROOT=%CD%"
set "BACKEND_PORT=8081"
set "FRONTEND_PORT=5173"
set "BACKEND_URL=http://localhost:%BACKEND_PORT%"
set "FRONTEND_URL=http://localhost:%FRONTEND_PORT%"
set "BACKEND_EXE=%ROOT%\target\release\qumail.exe"

echo ================================================
echo              QUMAIL DEMO LAUNCHER
echo ================================================
echo.

where cargo >nul 2>&1
if errorlevel 1 (
  echo cargo is not installed or not on PATH.
  exit /b 1
)
where node >nul 2>&1
if errorlevel 1 (
  echo node is not installed or not on PATH.
  exit /b 1
)
where npm >nul 2>&1
if errorlevel 1 (
  echo npm is not installed or not on PATH.
  exit /b 1
)

if not exist "%ROOT%\frontend\node_modules\" (
  echo Installing frontend dependencies...
  pushd "%ROOT%\frontend"
  call npm install
  if errorlevel 1 (
    popd
    echo npm install failed.
    exit /b 1
  )
  popd
)

if not exist "%BACKEND_EXE%" (
  echo Building release backend...
  cargo build --release --bin qumail
  if errorlevel 1 (
    echo Failed to build target\release\qumail.exe
    exit /b 1
  )
)

if not exist "%ROOT%\qumail.db" type nul > "%ROOT%\qumail.db"

echo Starting backend...
start "QuMail Backend" cmd /k "cd /d "%ROOT%" && set DATABASE_URL=sqlite:qumail.db && set PORT=%BACKEND_PORT% && set HOST=0.0.0.0 && set KEY_ROTATION_DAYS=30 && "%BACKEND_EXE%""

echo Waiting for backend...
powershell -NoProfile -Command "for ($i=0; $i -lt 40; $i++) { try { $r = Invoke-WebRequest -UseBasicParsing -Uri '%BACKEND_URL%/api/health' -TimeoutSec 2; if ($r.StatusCode -eq 200) { exit 0 } } catch {} Start-Sleep -Seconds 1 }; exit 1"
if errorlevel 1 (
  echo Backend failed to start.
  exit /b 1
)

echo Starting frontend...
start "QuMail Frontend" cmd /k "cd /d "%ROOT%\frontend" && npm run dev"

echo Waiting for frontend...
powershell -NoProfile -Command "for ($i=0; $i -lt 60; $i++) { try { $r = Invoke-WebRequest -UseBasicParsing -Uri '%FRONTEND_URL%' -TimeoutSec 2; if ($r.StatusCode -eq 200) { exit 0 } } catch {} Start-Sleep -Seconds 1 }; exit 1"
if errorlevel 1 (
  echo Frontend failed to start.
  exit /b 1
)

start "" "%FRONTEND_URL%"

echo.
echo QuMail is ready for demonstration.
echo Frontend: %FRONTEND_URL%
echo Backend:  %BACKEND_URL%
echo.
endlocal
exit /b 0
