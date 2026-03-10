pub mod schema;
pub mod models;
pub mod db;
pub mod handlers;

use actix_web::{web, App, HttpServer, middleware};
use actix_cors::Cors;
use dotenvy::dotenv;
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables from .env file
    dotenv().ok();
    
    // Initialize database connection pool
    let pool = db::init_pool();
    
    // Get server configuration from environment
    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let bind_address = format!("{}:{}", host, port);
    
    println!("Starting server at http://{}", bind_address);
    
    // Start HTTP server
    HttpServer::new(move || {
        // Configure CORS middleware for frontend communication
        // Allow frontend origin (default: http://localhost:8080 for Trunk dev server)
        let frontend_origin = env::var("FRONTEND_ORIGIN")
            .unwrap_or_else(|_| "http://localhost:8080".to_string());
        
        let cors = Cors::default()
            .allowed_origin(&frontend_origin)
            .allowed_origin("http://127.0.0.1:8080") // Also allow 127.0.0.1
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                actix_web::http::header::AUTHORIZATION,
                actix_web::http::header::ACCEPT,
                actix_web::http::header::CONTENT_TYPE,
            ])
            .supports_credentials()
            .max_age(3600);
        
        App::new()
            // Add CORS middleware
            .wrap(cors)
            // Add logging middleware
            .wrap(middleware::Logger::default())
            // Add JSON content-type middleware
            .wrap(middleware::NormalizePath::trim())
            // Share database pool with all handlers
            .app_data(web::Data::new(pool.clone()))
            // Configure API routes
            .route("/api/buildings", web::get().to(handlers::get_buildings))
            .route("/api/buildings", web::post().to(handlers::create_building))
            .route("/api/buildings/{id}", web::get().to(handlers::get_building_by_id))
    })
    .bind(&bind_address)?
    .run()
    .await
}
