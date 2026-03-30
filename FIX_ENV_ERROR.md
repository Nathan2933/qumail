# 🔧 Fix ParseIntError on Friend's PC

## Problem
```
Failed to load configuration: ParseIntError { kind: InvalidDigit }
```

This happens when the `.env` file has invalid values for `PORT` or `KEY_ROTATION_DAYS`.

## Solution

### Step 1: Check/Delete .env file

**Option A: Delete the .env file (Recommended)**
```cmd
cd E:\PQC
del .env
```

The batch file sets all needed environment variables, so `.env` is optional.

**Option B: Fix the .env file**

Make sure your `.env` file looks exactly like this (no extra spaces, no special characters):

```env
HOST=0.0.0.0
PORT=8081
DATABASE_URL=sqlite://E:\PQC\qumail.db
JWT_SECRET=your-super-secret-jwt-key-change-this-in-production
KEY_ROTATION_DAYS=30
```

**Important:**
- No spaces around the `=` sign
- PORT must be a number (8081)
- KEY_ROTATION_DAYS must be a number (30)
- No quotes around values
- No trailing spaces

### Step 2: Rebuild the backend

```cmd
cd E:\PQC
cargo build --release
```

### Step 3: Start the application

```cmd
START_QUMAIL.bat
```

## Common Causes

1. **Extra spaces in .env file:**
   ```
   PORT = 8081    ❌ Wrong
   PORT=8081      ✅ Correct
   ```

2. **Quotes around numbers:**
   ```
   PORT="8081"    ❌ Wrong
   PORT=8081      ✅ Correct
   ```

3. **Special characters:**
   ```
   PORT=8081#     ❌ Wrong
   PORT=8081      ✅ Correct
   ```

4. **Empty values:**
   ```
   PORT=          ❌ Wrong
   PORT=8081      ✅ Correct
   ```

## Quick Fix Script

Create a file `FIX_ENV.bat`:

```cmd
@echo off
echo Fixing .env file...
cd /d %~dp0

REM Delete old .env if exists
if exist .env del .env

REM Create clean .env file
(
echo HOST=0.0.0.0
echo PORT=8081
echo DATABASE_URL=sqlite://E:\PQC\qumail.db
echo JWT_SECRET=your-super-secret-jwt-key-change-this-in-production
echo KEY_ROTATION_DAYS=30
) > .env

echo .env file fixed!
echo.
echo Now rebuild: cargo build --release
pause
```

## Alternative: Don't use .env file

The `START_QUMAIL.bat` file sets all environment variables, so you don't need a `.env` file at all. Just delete it:

```cmd
del .env
```

Then run:
```cmd
START_QUMAIL.bat
```


