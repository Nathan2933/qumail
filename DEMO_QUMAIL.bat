@echo off
setlocal EnableExtensions
cd /d "%~dp0"

set "ROOT=%CD%"
set "BACKEND_PORT=8081"
set "FRONTEND_PORT=5173"
set "BACKEND_URL=http://localhost:%BACKEND_PORT%"
set "FRONTEND_URL=http://localhost:%FRONTEND_PORT%"
set "BACKEND_EXE=%ROOT%\target\release\qumail.exe"
rem Checks use 127.0.0.1: on some PCs "localhost" tries IPv6 first and the
rem check times out even though the backend (IPv4) is up.
set "HEALTH_URL=http://127.0.0.1:%BACKEND_PORT%/api/v1/health"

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

set "BACKEND_RUNNING="
powershell -NoProfile -Command "try { $r = Invoke-WebRequest -UseBasicParsing -Uri '%HEALTH_URL%' -TimeoutSec 2; if ($r.StatusCode -eq 200) { exit 1 } } catch {}; if (Get-NetTCPConnection -LocalPort %BACKEND_PORT% -State Listen -ErrorAction SilentlyContinue) { exit 2 }; exit 0"
if errorlevel 2 (
  echo Port %BACKEND_PORT% is in use by an old backend. Close the "QuMail Backend" window and try again.
  exit /b 1
)
if errorlevel 1 set "BACKEND_RUNNING=1"

if defined BACKEND_RUNNING goto backend_ready
rem Always build: an old qumail.exe would not have the /api/v1 routes.
echo Building release backend (quick if nothing changed)...
cargo build --release --bin qumail
if errorlevel 1 (
  echo Failed to build target\release\qumail.exe
  exit /b 1
)
echo Starting backend...
start "QuMail Backend" cmd /k "cd /d "%ROOT%" && set "DATABASE_URL=sqlite:qumail.db" && set "PORT=%BACKEND_PORT%" && set "HOST=0.0.0.0" && set "LOG_FORMAT=pretty" && "%BACKEND_EXE%""
:backend_ready

echo Waiting for backend...
powershell -NoProfile -Command "for ($i=0; $i -lt 60; $i++) { try { $r = Invoke-WebRequest -UseBasicParsing -Uri '%HEALTH_URL%' -TimeoutSec 2; if ($r.StatusCode -eq 200) { exit 0 } } catch {} Start-Sleep -Seconds 1 }; exit 1"
if errorlevel 1 (
  echo Backend did not answer %HEALTH_URL%. Check the "QuMail Backend" window.
  exit /b 1
)

echo Starting frontend...
start "QuMail Frontend" cmd /k "cd /d "%ROOT%\frontend" && npm run dev"

echo Waiting for frontend...
powershell -NoProfile -Command "for ($i=0; $i -lt 60; $i++) { try { $r = Invoke-WebRequest -UseBasicParsing -Uri 'http://127.0.0.1:%FRONTEND_PORT%' -TimeoutSec 2; if ($r.StatusCode -eq 200) { exit 0 } } catch {} Start-Sleep -Seconds 1 }; exit 1"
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
