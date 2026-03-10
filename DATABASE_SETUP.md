# Database Setup Guide

## Prerequisites

1. **PostgreSQL** installed and running
2. **Diesel CLI** (optional, for running migrations)

## Quick Setup

### Option 1: Using Diesel CLI (Recommended)

If you have Diesel CLI installed:

```bash
# Install Diesel CLI (one-time setup)
cargo install diesel_cli --no-default-features --features postgres

# Run migrations
diesel migration run
```

### Option 2: Manual SQL Execution

If you don't have Diesel CLI, you can run the migrations manually:

1. Create the database:
```sql
CREATE DATABASE campus_buildings;
```

2. Connect to the database and run the migration files in order:
   - `migrations/00000000000000_diesel_initial_setup/up.sql`
   - `migrations/2024030801_create_buildings/up.sql`

## Configuration

1. Copy `.env.example` to `.env`:
```bash
cp .env.example .env
```

2. Update the `DATABASE_URL` in `.env` with your PostgreSQL credentials:
```
DATABASE_URL=postgres://your_username:your_password@localhost/campus_buildings
```

## Verify Setup

The database should now have a `buildings` table with the following structure:

- `id` (SERIAL PRIMARY KEY)
- `name` (VARCHAR(255) NOT NULL)
- `building_type` (VARCHAR(50) NOT NULL)
- `address` (VARCHAR(500) NOT NULL)
- `capacity` (INTEGER NOT NULL, CHECK 1-10000)
- `floors` (INTEGER NOT NULL, CHECK 1-100)
- `year_built` (INTEGER NOT NULL, CHECK >= 1800)
- `description` (TEXT, NULLABLE)
- `created_at` (TIMESTAMP NOT NULL, DEFAULT CURRENT_TIMESTAMP)
- `updated_at` (TIMESTAMP NOT NULL, DEFAULT CURRENT_TIMESTAMP)

The table includes:
- An index on `building_type` for filtering performance
- An automatic trigger to update `updated_at` on row modifications

## Troubleshooting

### Windows: Missing Visual Studio Build Tools

If you get a linker error when installing Diesel CLI on Windows:

1. Download and install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)
2. Select "Desktop development with C++"
3. Restart your terminal after installation

### Connection Issues

- Ensure PostgreSQL is running
- Verify your credentials in `.env`
- Check that the database exists: `psql -l`
