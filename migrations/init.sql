-- Database initialization for Docker Compose
-- This runs automatically when postgres container first starts

-- Create application user and database
-- Note: The POSTGRES_USER/POSTGRES_DB env vars set up botuser/tradingbot

-- Grant privileges (handled by POSTGRES_USER creation in docker-compose)
-- Run schema
\i /docker-entrypoint-initdb.d/001_initial_schema.sql