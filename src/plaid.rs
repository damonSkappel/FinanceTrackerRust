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

impl BalanceResponse {
    pub fn real_balance(&self) -> i64{
        let mut total = 0;
        for account in &self.accounts {
            let account_balance = account.relevant_balance().unwrap_or(0);
            match account.account_type.as_str() {
                "depository" => {total += account_balance},
                "credit" => {total -= account_balance},
                _ => {},
            }
        }
        total
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    fn parse_balance_json() -> BalanceResponse {
        let json = include_str!("../fixtures/balances.json");
        parse_balances(json).expect("balances fixture should parse")
    }

    fn parse_balance_edge_case_json() -> BalanceResponse {
        let json = include_str!("../fixtures/balances_edge_cases.json");
        parse_balances(json).expect("edge case fixture should parse.")
    }

    fn find_matching_account<'a>(account_name: &str, response: &'a BalanceResponse) -> &'a Account {
        response.accounts.iter().find(|account| account.name == account_name).expect("fixture should have account name")
    }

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

    #[test]
    fn test_relevant_balance_depository(){
        let response = parse_balance_json();
        let checking = find_matching_account("Plaid Checking", &response);
        let type_of_account = checking.relevant_balance().expect("should return an account");

        assert_eq!(type_of_account, 10000)
    }

    #[test]
    fn test_relevant_balance_credit(){
        let response = parse_balance_json();
        let credit = find_matching_account("Plaid Business Credit Card", &response);
        let type_of_account = credit.relevant_balance().expect("should return a valid credit account");

        assert_eq!(type_of_account, 502000)
    }

    #[test]
    fn test_relevant_balance_none(){
        let response = parse_balance_edge_case_json();
        let none = find_matching_account("Null Available Checking", &response);
        let type_of_account = none.relevant_balance();

        assert_eq!(type_of_account, None)
    }

}