use axum::{
    Router,
    routing::{get,post},
    extract::Path,
    http::StatusCode,
};

async fn root()->(StatusCode, &'static str){
    (StatusCode::OK, "HELLO HOW ARE YOU")
}

async fn any(Path(something): Path<String>) -> (StatusCode, String){
    (StatusCode::OK, something)
}

#[tokio::main]
async fn main(){

    let app=Router::new()
        .route("/",get(root))
        .route("/{*something}",get(any).post(any));

    let listener=tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(listener,app).await.unwrap();

}
