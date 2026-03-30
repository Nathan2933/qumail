@echo off
cls
echo.
echo ============================================
echo      FIXING .ENV FILE ERROR
echo ============================================
echo.

cd /d %~dp0

REM Delete old .env if it exists (might have invalid values)
if exist .env (
    echo Deleting old .env file...
    del .env
)

echo Creating clean .env file...
(
echo HOST=0.0.0.0
echo PORT=8081
echo DATABASE_URL=sqlite:qumail.db
echo JWT_SECRET=your-super-secret-jwt-key-change-this-in-production
echo KEY_ROTATION_DAYS=30
) > .env

echo.
echo [OK] .env file created successfully!
echo.
echo Next steps:
echo 1. Rebuild backend: cargo build --release
echo 2. Start application: START_QUMAIL.bat
echo.
pause

