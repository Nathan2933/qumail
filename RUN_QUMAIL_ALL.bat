@echo off
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"

set "ROOT=%CD%"
set "BACKEND_PORT=8081"
set "FRONTEND_PORT=5173"
set "BACKEND_URL=http://localhost:%BACKEND_PORT%"
set "FRONTEND_URL=http://localhost:%FRONTEND_PORT%"
set "BACKEND_EXE=%ROOT%\target\release\qumail.exe"
set "BENCH_EXE=%ROOT%\target\release\benchmark.exe"
set "FINAL_CSV=%ROOT%\benchmark_results_final.csv"

:menu
cls
echo ================================================
echo              QUMAIL PROJECT RUNNER
echo ================================================
echo.
echo 1. Run Full Application
echo 2. Run Backend Only
echo 3. Run Frontend Only
echo 4. Run Cryptographic Tests
echo 5. Run Benchmarks
echo 6. Run Tests + Benchmarks
echo 7. Build Release Version
echo 8. Open Benchmark Results
echo 9. Exit
echo.
set "CHOICE="
set /p CHOICE=Select option [1-9]: 

if "%CHOICE%"=="1" goto run_full
if "%CHOICE%"=="2" goto run_backend
if "%CHOICE%"=="3" goto run_frontend
if "%CHOICE%"=="4" goto run_tests
if "%CHOICE%"=="5" goto run_bench
if "%CHOICE%"=="6" goto run_tests_bench
if "%CHOICE%"=="7" goto build_release
if "%CHOICE%"=="8" goto open_csv
if "%CHOICE%"=="9" goto end
echo Invalid option.
pause
goto menu

:run_full
call :require_cargo
if errorlevel 1 goto menu
call :require_node
if errorlevel 1 goto menu
call :ensure_frontend_deps
if errorlevel 1 goto menu
call :ensure_backend_release
if errorlevel 1 goto menu
call :start_backend_window
call :wait_backend
if errorlevel 1 goto menu
call :start_frontend_window
call :wait_frontend
if errorlevel 1 goto menu
echo.
echo Frontend: %FRONTEND_URL%
echo Backend:  %BACKEND_URL%
echo Health:   %BACKEND_URL%/api/health
echo.
pause
goto menu

:run_backend
call :require_cargo
if errorlevel 1 goto menu
call :ensure_backend_release
if errorlevel 1 goto menu
call :start_backend_window
call :wait_backend
if errorlevel 1 goto menu
echo Backend: %BACKEND_URL%
echo Health:  %BACKEND_URL%/api/health
pause
goto menu

:run_frontend
call :require_node
if errorlevel 1 goto menu
call :ensure_frontend_deps
if errorlevel 1 goto menu
call :start_frontend_window
call :wait_frontend
if errorlevel 1 goto menu
echo Frontend: %FRONTEND_URL%
pause
goto menu

:run_tests
call :require_cargo
if errorlevel 1 goto menu
echo Running cargo test...
cargo test
echo.
pause
goto menu

:run_bench
call :require_cargo
if errorlevel 1 goto menu
echo Running release benchmark...
cargo run --release --bin benchmark -- --output "%ROOT%\benchmark_results.csv"
if errorlevel 1 (
  echo Benchmark failed.
  pause
  goto menu
)
if not exist "%ROOT%\benchmark_results.csv" (
  echo benchmark_results.csv was not created.
) else (
  echo Wrote %ROOT%\benchmark_results.csv
)
pause
goto menu

:run_tests_bench
call :require_cargo
if errorlevel 1 goto menu
echo Running cargo test...
cargo test
if errorlevel 1 (
  echo Tests failed. Skipping benchmark.
  pause
  goto menu
)
echo Running release benchmark...
cargo run --release --bin benchmark -- --output "%ROOT%\benchmark_results.csv"
pause
goto menu

:build_release
call :require_cargo
if errorlevel 1 goto menu
call :require_node
if errorlevel 1 goto menu
call :ensure_frontend_deps
if errorlevel 1 goto menu
echo Building backend release...
cargo build --release
if errorlevel 1 (
  echo Backend release build failed.
  pause
  goto menu
)
echo Building frontend production bundle...
pushd "%ROOT%\frontend"
call npm run build
set "FE_ERR=!ERRORLEVEL!"
popd
if not "!FE_ERR!"=="0" (
  echo Frontend production build failed.
  pause
  goto menu
)
echo Release backend and frontend build finished.
pause
goto menu

:open_csv
if exist "%FINAL_CSV%" (
  start "" "%FINAL_CSV%"
) else if exist "%ROOT%\benchmark_results.csv" (
  echo benchmark_results_final.csv not found. Opening benchmark_results.csv
  start "" "%ROOT%\benchmark_results.csv"
) else (
  echo No benchmark CSV found. Run option 5 first.
)
pause
goto menu

:require_cargo
where cargo >nul 2>&1
if errorlevel 1 (
  echo cargo is not installed or not on PATH.
  pause
  exit /b 1
)
exit /b 0

:require_node
where node >nul 2>&1
if errorlevel 1 (
  echo node is not installed or not on PATH.
  pause
  exit /b 1
)
where npm >nul 2>&1
if errorlevel 1 (
  echo npm is not installed or not on PATH.
  pause
  exit /b 1
)
exit /b 0

:ensure_frontend_deps
if exist "%ROOT%\frontend\node_modules\" exit /b 0
echo frontend\node_modules missing. Running npm install...
pushd "%ROOT%\frontend"
call npm install
set "NPM_ERR=!ERRORLEVEL!"
popd
if not "!NPM_ERR!"=="0" (
  echo npm install failed.
  pause
  exit /b 1
)
exit /b 0

:ensure_backend_release
if exist "%BACKEND_EXE%" exit /b 0
echo Release backend binary not found. Building cargo --release...
cargo build --release --bin qumail
if errorlevel 1 (
  echo Failed to build target\release\qumail.exe
  pause
  exit /b 1
)
if not exist "%BACKEND_EXE%" (
  echo Build reported success but %BACKEND_EXE% is missing.
  pause
  exit /b 1
)
exit /b 0

:start_backend_window
if not exist "%ROOT%\qumail.db" type nul > "%ROOT%\qumail.db"
echo Starting backend on port %BACKEND_PORT%...
start "QuMail Backend" cmd /k "cd /d "%ROOT%" && set DATABASE_URL=sqlite:qumail.db && set PORT=%BACKEND_PORT% && set HOST=0.0.0.0 && set KEY_ROTATION_DAYS=30 && "%BACKEND_EXE%""
exit /b 0

:start_frontend_window
echo Starting frontend on port %FRONTEND_PORT%...
start "QuMail Frontend" cmd /k "cd /d "%ROOT%\frontend" && npm run dev"
exit /b 0

:wait_backend
echo Waiting for backend %BACKEND_URL%/api/health ...
powershell -NoProfile -Command "for ($i=0; $i -lt 40; $i++) { try { $r = Invoke-WebRequest -UseBasicParsing -Uri '%BACKEND_URL%/api/health' -TimeoutSec 2; if ($r.StatusCode -eq 200) { exit 0 } } catch {} Start-Sleep -Seconds 1 }; exit 1"
if errorlevel 1 (
  echo Backend failed to start or health check did not return 200.
  pause
  exit /b 1
)
echo Backend is up.
exit /b 0

:wait_frontend
echo Waiting for frontend %FRONTEND_URL% ...
powershell -NoProfile -Command "for ($i=0; $i -lt 60; $i++) { try { $r = Invoke-WebRequest -UseBasicParsing -Uri '%FRONTEND_URL%' -TimeoutSec 2; if ($r.StatusCode -eq 200) { exit 0 } } catch {} Start-Sleep -Seconds 1 }; exit 1"
if errorlevel 1 (
  echo Frontend failed to start on port %FRONTEND_PORT%.
  pause
  exit /b 1
)
echo Frontend is up.
exit /b 0

:end
endlocal
exit /b 0
