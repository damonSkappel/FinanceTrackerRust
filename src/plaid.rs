use serde::{Deserialize};
#[derive(Deserialize, Debug)]
pub struct  Account {
    account_id: String,
    pub name: String,
    mask: Option<String>,
    #[serde(rename = "type")]
    account_type: String,
    subtype: Option<String>,
    balances: Balances,
}
#[derive(Deserialize,Debug)]
pub struct BalanceResponse {
   pub accounts: Vec<Account>
}
#[derive(Deserialize, Debug)]
pub struct Balances {
    pub available: Option<f64>,
    pub current: Option<f64>,
    pub iso_currency_code: Option<String>,
    pub limit: Option<f64>,
}

pub fn parse_balances(json: &str) -> Result<BalanceResponse, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn from_dollar_to_cents(dollars: f64) -> i64 {
    let multiplied = dollars * 100.0;
    multiplied.round() as i64
}

impl Account {
    //will return the  balance that matters for this kind of account in cents, otherwise none.
    //Like a checking/savings (depository) should use available, to see what kind of money
    //you can spend. While a credit card (credit) should use current as money that counts against you.
    pub fn relevant_balance(&self) -> Option<i64>{
        match self.account_type.as_str() {
            "depository" => self.balances.available,
            "credit" => self.balances.current,
            _ => None,
        }.map(from_dollar_to_cents)
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_dollar_to_cents(){
        let result = from_dollar_to_cents(111.96);
        assert_eq!(result, 11196)
    }
    #[test]
    fn test_negative_from_dollar_to_cents(){
        let result = from_dollar_to_cents(-1123.99);
        assert_eq!(result, -112399)
    }

    #[test]
    fn test_zero_from_dollar_to_cents(){
        let result = from_dollar_to_cents(100.00);
        assert_eq!(result, 10000)
    }

    #[test]
    fn test_trap_from_dollar_to_cents(){
        let result = from_dollar_to_cents(72.1);
        assert_eq!(result, 7210)
    }


}