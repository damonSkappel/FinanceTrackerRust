12/16/2026

- I was able to get all of the json in the files to print out after they get parsed by serde. 
- I also added a function that I will be using soon that takes in the dollars + cents that plaid gives me and I converted them to integers in just cents. This was they are easier to deal with. I also made tests in the bottom of that file to test that the dollars are being converted to cents correctly. 
- Also after probably longer than needed, I waited got the project on GitHub. 

- I also made the relevant_balances function that looks at the account type and if it is depository you should use the available, and if it is credit, use current. 

****

12/17/2026

- I finished tests that I started yesterday. These test cases of when an account is depository, credit, none. Tests the relevant balances function and makes sure that the relevant balances is returning the correct cents value from the correct type (available, current).
- This should maybe go into features, but not rn. I made a function that takes in Vec of accounts and a for loop goes over them and used relevant_balance to either add the accounts total to 'total' or subtract it. Making tests next. 
****