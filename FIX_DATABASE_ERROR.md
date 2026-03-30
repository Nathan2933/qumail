# 🔧 Fix Database Error on Friend's PC

## Error
```
unable to open database file
```

## Quick Fix (3 Steps)

### Step 1: Run the fix script
```cmd
cd E:\PQC
FIX_DATABASE.bat
```

This will:
- Fix the `.env` file if it has wrong database path
- Create the database file if it doesn't exist

### Step 2: Rebuild the backend
```cmd
cargo build --release
```

### Step 3: Start the application
```cmd
START_QUMAIL.bat
```

---

## Manual Fix (if script doesn't work)

### Option 1: Delete .env file (Easiest)
```cmd
cd E:\PQC
del .env
START_QUMAIL.bat
```

The batch file sets all environment variables, so `.env` is optional.

### Option 2: Fix .env file manually

Edit `.env` file and make sure this line is:
```
DATABASE_URL=sqlite:qumail.db
```

**NOT:**
- ❌ `DATABASE_URL=sqlite://E:\PQC\qumail.db` (absolute path with backslashes)
- ❌ `DATABASE_URL=sqlite:///E:/PQC/qumail.db` (absolute path)
- ✅ `DATABASE_URL=sqlite:qumail.db` (relative path - works on any PC)

### Option 3: Create database file manually
```cmd
cd E:\PQC
type nul > qumail.db
```

Then start:
```cmd
START_QUMAIL.bat
```

---

## Why This Happens

1. **Wrong path format**: SQLite URLs with Windows backslashes don't work
2. **Absolute paths**: `sqlite://E:\PQC\qumail.db` won't work on different PCs
3. **Missing file**: Database file doesn't exist and can't be created

## Solution

Use **relative path**: `sqlite:qumail.db`

This works on any PC because:
- It's relative to where you run the program
- No drive letters or absolute paths
- Works regardless of where the project is located

---

## After Fixing

The backend will automatically:
1. Create the database file if it doesn't exist
2. Create all tables
3. Initialize the schema

You should see:
```
✅ Database connection established
```


