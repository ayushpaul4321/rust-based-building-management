use diesel::pg::PgConnection;
use diesel::r2d2::{ConnectionManager, Pool};
use std::env;

/// Type alias for the database connection pool
pub type DbPool = Pool<ConnectionManager<PgConnection>>;

/// Initialize the database connection pool from DATABASE_URL environment variable
///
/// # Returns
/// * `DbPool` - A configured connection pool ready for use
///
/// # Panics
/// * If DATABASE_URL environment variable is not set
/// * If the connection pool cannot be created
///
/// # Example
/// ```no_run
/// use backend::db::init_pool;
/// let pool = init_pool();
/// ```
pub fn init_pool() -> DbPool {
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in environment");
    
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    
    Pool::builder()
        .max_size(10) // Configure pool with appropriate size limit
        .build(manager)
        .expect("Failed to create database connection pool")
}

use diesel::prelude::*;
use crate::models::Building;

/// Find all buildings of a specific type, ordered alphabetically by name
///
/// # Arguments
/// * `conn` - A mutable reference to a database connection
/// * `building_type` - The type of building to filter by ("Academic" or "Hostel")
///
/// # Returns
/// * `QueryResult<Vec<Building>>` - A result containing a vector of buildings matching the type
///
/// # Example
/// ```no_run
/// use backend::db::{init_pool, find_buildings_by_type};
/// let pool = init_pool();
/// let mut conn = pool.get().unwrap();
/// let academic_buildings = find_buildings_by_type(&mut conn, "Academic").unwrap();
/// ```
pub fn find_buildings_by_type(
    conn: &mut PgConnection,
    bldg_type: &str,
) -> QueryResult<Vec<Building>> {
    use crate::schema::buildings::dsl::*;
    
    buildings
        .filter(building_type.eq(bldg_type))
        .order(name.asc())
        .load::<Building>(conn)
}

/// Find all buildings in the database, ordered alphabetically by name
///
/// # Arguments
/// * `conn` - A mutable reference to a database connection
///
/// # Returns
/// * `QueryResult<Vec<Building>>` - A result containing a vector of all buildings
///
/// # Example
/// ```no_run
/// use backend::db::{init_pool, find_all_buildings};
/// let pool = init_pool();
/// let mut conn = pool.get().unwrap();
/// let all_buildings = find_all_buildings(&mut conn).unwrap();
/// ```
pub fn find_all_buildings(conn: &mut PgConnection) -> QueryResult<Vec<Building>> {
    use crate::schema::buildings::dsl::*;
    
    buildings
        .order(name.asc())
        .load::<Building>(conn)
}

use crate::models::NewBuilding;

/// Create a new building in the database
///
/// # Arguments
/// * `conn` - A mutable reference to a database connection
/// * `new_building` - The building data to insert
///
/// # Returns
/// * `QueryResult<Building>` - A result containing the created building with auto-generated fields
///
/// # Note
/// The database automatically sets `created_at` and `updated_at` timestamps
///
/// # Example
/// ```no_run
/// use backend::db::{init_pool, create_building};
/// use backend::models::NewBuilding;
/// let pool = init_pool();
/// let mut conn = pool.get().unwrap();
/// let new_building = NewBuilding {
///     name: "Engineering Block A".to_string(),
///     building_type: "Academic".to_string(),
///     address: "123 Campus Drive".to_string(),
///     capacity: 500,
///     floors: 5,
///     year_built: 2020,
///     description: Some("Main engineering building".to_string()),
/// };
/// let created = create_building(&mut conn, &new_building).unwrap();
/// ```
pub fn create_building(
    conn: &mut PgConnection,
    new_building: &NewBuilding,
) -> QueryResult<Building> {
    use crate::schema::buildings::dsl::*;
    
    diesel::insert_into(buildings)
        .values(new_building)
        .get_result(conn)
}

/// Find a building by its ID
///
/// # Arguments
/// * `conn` - A mutable reference to a database connection
/// * `building_id` - The ID of the building to retrieve
///
/// # Returns
/// * `QueryResult<Building>` - A result containing the building if found, or an error if not found
///
/// # Example
/// ```no_run
/// use backend::db::{init_pool, find_building_by_id};
/// let pool = init_pool();
/// let mut conn = pool.get().unwrap();
/// let building = find_building_by_id(&mut conn, 1).unwrap();
/// ```
pub fn find_building_by_id(
    conn: &mut PgConnection,
    building_id: i32,
) -> QueryResult<Building> {
    use crate::schema::buildings::dsl::*;
    
    buildings
        .find(building_id)
        .first(conn)
}
