//! Writes the boundary contract sample that the TypeScript tests read.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut s = bs_wasm::Session::default();
    let out = s.add_source("sample", "chat", "10:00 Ana: [db] decided sqlite\n11:00 Ben: [db] switch to postgres instead of sqlite after the budget decision").map_err(|_| "add")?;
    let value: serde_json::Value = serde_json::from_str(&out)?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}
