use crate::plaid::{parse_balances, BalanceResponse};

mod plaid;

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let contents = std::fs::read_to_string("fixtures/balances.json")?;
    let response: BalanceResponse = parse_balances(&contents)?;

    println!("{:#?}", response);

    Ok(())
}


