-- Create buildings table
CREATE TABLE buildings (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    building_type VARCHAR(50) NOT NULL,
    address VARCHAR(500) NOT NULL,
    capacity INTEGER NOT NULL CHECK (capacity >= 1 AND capacity <= 10000),
    floors INTEGER NOT NULL CHECK (floors >= 1 AND floors <= 100),
    year_built INTEGER NOT NULL CHECK (year_built >= 1800),
    description TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Add index on building_type for filtering performance
CREATE INDEX idx_buildings_building_type ON buildings(building_type);

-- Set up automatic updated_at trigger
SELECT diesel_manage_updated_at('buildings');
