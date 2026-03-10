use actix_web::{web, HttpResponse};
use crate::db::{DbPool, find_buildings_by_type, find_all_buildings, create_building as db_create_building, find_building_by_id};
use crate::models::{ApiError, BuildingQuery, NewBuilding};

/// Handler for GET /api/buildings
/// Retrieves buildings with optional type filtering
pub async fn get_buildings(
    query: web::Query<BuildingQuery>,
    pool: web::Data<DbPool>,
) -> Result<HttpResponse, ApiError> {
    // Step 1: Extract and validate building type
    let building_type = match &query.building_type {
        Some(t) => {
            // Validate building type
            if t != "Academic" && t != "Hostel" {
                return Err(ApiError::new(
                    format!("Invalid building type: {}", t),
                    400,
                ));
            }
            Some(t.clone())
        }
        None => None,
    };
    
    // Step 2: Get database connection from pool
    let mut conn = pool.get().map_err(|e| {
        ApiError::new(
            format!("Database connection error: {}", e),
            500,
        )
    })?;
    
    // Step 3: Execute query based on filter
    let buildings = web::block(move || {
        match building_type {
            Some(bt) => find_buildings_by_type(&mut conn, &bt),
            None => find_all_buildings(&mut conn),
        }
    })
    .await
    .map_err(|e| ApiError::new(
        format!("Blocking error: {}", e),
        500,
    ))?
    .map_err(|e| ApiError::from(e))?;
    
    // Step 4: Return JSON response
    Ok(HttpResponse::Ok().json(buildings))
}

/// Handler for POST /api/buildings
/// Creates a new building record
pub async fn create_building(
    building: web::Json<NewBuilding>,
    pool: web::Data<DbPool>,
) -> Result<HttpResponse, ApiError> {
    // Step 1: Validate building data
    building.validate()?;
    
    // Step 2: Get database connection from pool
    let mut conn = pool.get().map_err(|e| {
        ApiError::new(
            format!("Database connection error: {}", e),
            500,
        )
    })?;
    
    // Step 3: Create building in database
    let building_data = building.into_inner();
    let created_building = web::block(move || {
        db_create_building(&mut conn, &building_data)
    })
    .await
    .map_err(|e| ApiError::new(
        format!("Blocking error: {}", e),
        500,
    ))?
    .map_err(|e| ApiError::from(e))?;
    
    // Step 4: Return HTTP 201 with created building
    Ok(HttpResponse::Created().json(created_building))
}

/// Handler for GET /api/buildings/{id}
/// Retrieves a specific building by ID
pub async fn get_building_by_id(
    id: web::Path<i32>,
    pool: web::Data<DbPool>,
) -> Result<HttpResponse, ApiError> {
    // Step 1: Extract building ID from path parameter
    let building_id = id.into_inner();
    
    // Step 2: Get database connection from pool
    let mut conn = pool.get().map_err(|e| {
        ApiError::new(
            format!("Database connection error: {}", e),
            500,
        )
    })?;
    
    // Step 3: Find building by ID
    let building = web::block(move || {
        find_building_by_id(&mut conn, building_id)
    })
    .await
    .map_err(|e| ApiError::new(
        format!("Blocking error: {}", e),
        500,
    ))?
    .map_err(|e| ApiError::from(e))?;
    
    // Step 4: Return HTTP 200 with building
    Ok(HttpResponse::Ok().json(building))
}
