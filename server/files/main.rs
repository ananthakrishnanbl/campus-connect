mod psql;
mod structs;
mod handlers;
mod authenticate;
mod router;

#[tokio::main]
async fn main(){

    dotenvy::dotenv().ok();


    let pool=psql::connect().await.unwrap();
    
    sqlx::migrate!().run(&pool).await.unwrap();

    let app=router::new_router(pool);

    let listener=tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(listener,app).await.unwrap();

}
