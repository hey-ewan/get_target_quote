use dcap_ql::{quote, target_info};
use serde::Deserialize;
use serde_json::json;
use sgx_isa::Report;
use warp::Filter;

#[derive(Deserialize)]
struct QuoteBody {
    report: Vec<u8>,
}

#[tokio::main]
async fn main() {
    let quote_route = warp::path("quote")
        .and(warp::post())
        .and(warp::body::json())
        .and_then(handle_quote);

    let targetinfo_route = warp::path("targetinfo")
        .and(warp::get())
        .and_then(handle_targetinfo);

    let routes = quote_route.or(targetinfo_route);

    warp::serve(routes).run(([0, 0, 0, 0], 8082)).await;
}

async fn handle_quote(body: serde_json::Value) -> Result<impl warp::Reply, warp::Rejection> {
    println!("=== QUOTE REQUEST ===");
    println!("Received body: {}", body["report"].clone());

    let qu: QuoteBody = serde_json::from_value(body).unwrap();

    println!("{:?}", &qu.report);
    let report = Report::try_copy_from(&qu.report).unwrap();

    println!("Successfully deserialized report");
    println!("Report CPUSVN: {:?}", &report.cpusvn);

    let quote = quote(&report).map_err(|e| {
        println!("ERROR: Failed to generate quote: {:?}", e);
        warp::reject::custom(QuoteGenerationError)
    })?;

    println!("Successfully generated quote of {} bytes", quote.len());

    let response = json!({
        "quote": quote
    });

    println!("Returning response: {}", response);
    Ok(warp::reply::json(&response))
}

async fn handle_targetinfo() -> Result<impl warp::Reply, warp::Rejection> {
    let target_info = target_info().map_err(|_| warp::reject::custom(TargetInfoError))?;

    Ok(warp::reply::json(&json!({
        "target_info": target_info.as_ref()
    })))
}
