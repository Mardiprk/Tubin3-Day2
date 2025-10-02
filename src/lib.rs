// private key: "XEGdhrF2ZzmaduJ93fPwiXM4f9JVv6qesXztgBQosLEYmKhNhKkHYHgpicGokynFW91rUs5tAEDFHnc31EyDrnq"
// wallet address: 82DZHPKvTpmDak8DDWSYGnzjAL6H7EwbBabJKP9r7gyT

#[cfg(test)]
mod tests {
    use solana_program::example_mocks::solana_sdk::{system_instruction::{self, transfer}, system_program};
    use solana_sdk::{
        hash::hash, message::Message, pubkey::Pubkey, signature::{self, read_keypair_file, Keypair, Signer
    }, transaction::Transaction
,   instruction::{Instruction, AccountMeta}};
    use solana_client::{ nonblocking::rpc_client, rpc_client::RpcClient};
    use bs58;
    use std::str::FromStr;
    use std::io::{self, BufRead};

    const RPC_URL: &str = "https://turbine-solanad-4cde.devnet.rpcpool.com/9a9da9cf-6db1-47dc-839a-55aca5c9c80a";

    #[test]
    fn keygen(){
        let kp = Keypair::new(); 
        println!("my wallet: {}", kp.pubkey());
        println!("{:?}", kp.to_bytes());
    }

    #[test]
    fn base58_to_wallet(){
        println!("Input your private key as base58 string:");
        let stdin = io::stdin();
        let base58 = stdin.lock().lines().next().unwrap().unwrap();
        println!("Your wallet file format is:");
        let wallet = bs58::decode(base58).into_vec().unwrap();
        println!("{:?}", wallet);
    }

    #[test]
    fn wallet_to_base58() {
    println!("Input your private key as a JSON byte array (e.g.
    [12,34,...]):");
    let stdin = io::stdin();
    let wallet = stdin
    .lock()
    .lines()
    .next()
    .unwrap()
    .unwrap()
    .trim_start_matches('[')
    .trim_end_matches(']').split(',')
    .map(|s| s.trim().parse::<u8>().unwrap())
    .collect::<Vec<u8>>();
        println!("Your Base58-encoded private key is:");
        let base58 = bs58::encode(wallet).into_string();
        println!("{:?}", base58);
    }

    #[test]
    fn claim_airdrop(){
        let keypair = read_keypair_file("dev-wallet.json").expect("Couldn't find the file");

        // establishing a solana devnet connection
        let client = RpcClient::new(RPC_URL.to_string());
        
        match client.request_airdrop(&keypair.pubkey(), 2_000_000_000u64){
            Ok(sig) =>{
                println!("Success! Check your TX here:");
                println!("https://explorer.solana.com/tx/{}?cluster=devnet",sig);
            },
            Err(e) => {
                println!("Airdrop Failed: {}", e);
            }
        }
    }

    #[test]
    fn transfer_sol(){
        let keypair = read_keypair_file("dev-wallet.json").expect("Couldn't find the file");
        
        //generating a sig from keypair
        let pubkey = keypair.pubkey();
        let message_bytes = b"I verify my Solana Keypair!"; // seed
        let sig = keypair.sign_message(message_bytes);
        let sig_hashed = hash(sig.as_ref());

        //verifying the sig from the pubkey
        match sig.verify(&pubkey.to_bytes(), &sig_hashed.to_bytes()) {
            true => println!("Sign Verified"),
            false => println!("verification failed"),
        }

        let to_pubkey = Pubkey::from_str("1GDuoiZRcDwNC7GPQtHGwg1LSwnb8U77nA8MPyiTafA").unwrap();
        let rpc_client = RpcClient::new(RPC_URL);

        let recent_blockhash = rpc_client.get_latest_blockhash().expect("Failed to get recent blockhash");
        let transaction = Transaction::new_signed_with_payer(
            &[transfer(&keypair.pubkey(), &to_pubkey, 1_000_000)],
            Some(&keypair.pubkey()),
            &vec![&keypair],
            recent_blockhash
        );
    
        let signature = rpc_client
            .send_and_confirm_transaction(&transaction)
            .expect("Failed to send transaction");
            println!(
            "Success! Check out your TX here:
            https://explorer.solana.com/tx/{}/?cluster=devnet",
            signature
        );
    }   

    #[test]
    fn drain_wallet(){
        let keypair = read_keypair_file("dev-wallet.json").expect("Couldn't find the file");
        let rpc_client = RpcClient::new(RPC_URL);
        let balance = rpc_client.get_balance(&keypair.pubkey()).expect("Failed to get balance.");

        if balance == 0{
            println!("balance is empty!");
            return;
        }
        
        let recent_blockhash = rpc_client.get_latest_blockhash().expect("Failed to get blockhash");
        let to_pubkey = Pubkey::from_str("1GDuoiZRcDwNC7GPQtHGwg1LSwnb8U77nA8MPyiTafA").unwrap();

        let message = Message::new_with_blockhash(
            &[transfer(&keypair.pubkey(), &to_pubkey, balance)],
             Some(&keypair.pubkey()),
             &recent_blockhash);

        // calculating the fees of msg
        let fee = rpc_client.get_fee_for_message(&message).expect("Filed to get fee");
        
        //remaining amount to sent to the devent wallet
        let transfer_amount = balance - fee;

        let transaction = Transaction::new_signed_with_payer(
            &[transfer(&keypair.pubkey(),
            &to_pubkey, transfer_amount)],
            Some(&keypair.pubkey()), &vec![&keypair],
            recent_blockhash);

        let signature = rpc_client.send_and_confirm_transaction(&transaction).expect("Failed to send transaction");
        println!("Drained Tx: https://solana.fm/address/{}/transactions?cluster=devnet-alpha", signature);
    }
    #[test]
    fn initialize_account() {
        let signer = read_keypair_file("dev-wallet.json")
            .expect("Couldn't find dev-wallet.json");
        
        println!("Initializing account for wallet: {}", signer.pubkey());
        
        let rpc_client = RpcClient::new(RPC_URL);
        
        let turbin3_prereq_program = Pubkey::from_str("TRBZyQHB3m68FGeVsqTK39Wm4xejadjVhP5MAZaKWDM")
            .expect("Invalid program ID");
        
        let system_program_id = system_program::id();
        
        let signer_pubkey = signer.pubkey();
        let seeds = &[b"prereqs".as_ref(), signer_pubkey.as_ref()];
        let (prereq_pda, _bump) = Pubkey::find_program_address(seeds, &turbin3_prereq_program);
        
        println!("Your PDA will be: {}", prereq_pda);
        
        match rpc_client.get_account(&prereq_pda) {
            Ok(_) => {
                println!("Account already initialized!");
                return;
            }
            Err(_) => println!("Account not found, initializing..."),
        }
        
        let data = vec![175, 175, 109, 31, 13, 152, 155, 237]; // Example - verify from IDL
        
        let accounts = vec![
            AccountMeta::new(signer.pubkey(), true),     // user (signer, writable)
            AccountMeta::new(prereq_pda, false),         // prereq account (writable)
            AccountMeta::new_readonly(system_program_id, false), // system program
        ];
        
        let blockhash = rpc_client
            .get_latest_blockhash()
            .expect("Failed to get recent blockhash");
        
        let instruction = Instruction {
            program_id: turbin3_prereq_program,
            accounts,
            data,
        };
        
        let transaction = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&signer.pubkey()),
            &[&signer],
            blockhash,
        );
        
        println!("Sending initialization transaction...");
        let signature = rpc_client
            .send_and_confirm_transaction(&transaction)
            .expect("Failed to send transaction");
        
        println!("Success! Account initialized.");
        println!("TX: https://explorer.solana.com/tx/{}/?cluster=devnet", signature);
        println!("\nNow you can run submit_completion!");
    }

    #[test]
    fn submit_completion(){
        let signer = read_keypair_file("dev-wallet.json").expect("Couldn't find Turbin3 wallet file");
        println!("Submitting completion for wallet: {}", signer.pubkey());
        let rpc_client = RpcClient::new(RPC_URL);
        let mint = Keypair::new();
        println!("NFT Mint address: {}", mint.pubkey());
    
        let turbin3_prereq_program = Pubkey::from_str("TRBZyQHB3m68FGeVsqTK39Wm4xejadjVhP5MAZaKWDM")
            .expect("Invalid program ID");
        
        let collection = Pubkey::from_str("5ebsp5RChCGK7ssRZMVMufgVZhd2kFbNaotcZ5UvytN2")
            .expect("Invalid collection address");
        
        let mpl_core_program = Pubkey::from_str("CoREENxT6tW1HoK8ypY1SxRMZTcVPm7R94rH4PZNhX7d")
            .expect("Invalid MPL Core program");
        
        let system_program_id = system_program::id();
        
        let signer_pubkey = signer.pubkey();
        let seeds = &[b"prereqs".as_ref(), signer_pubkey.as_ref()];
        let (prereq_pda, _bump) = Pubkey::find_program_address(seeds, &turbin3_prereq_program);
        
        println!("Your PDA account: {}", prereq_pda);
        
        let authority = Pubkey::from_str("5xstXUdRJKxRrqbJuo5SAfKf68y7afoYwTeH1FXbsA3k")
            .expect("Invalid authority address");
        
        println!("Authority PDA: {}", authority);
        
        let data = vec![77, 124, 82, 163, 21, 133, 181, 206];
        
        let accounts = vec![
            AccountMeta::new(signer.pubkey(), true),        // user (signer, writable)
            AccountMeta::new(prereq_pda, false),            // prereq account (writable)
            AccountMeta::new(mint.pubkey(), true),          // mint (signer, writable)
            AccountMeta::new(collection, false),            // collection (writable)
            AccountMeta::new_readonly(authority, false),    // authority PDA (read-only)
            AccountMeta::new_readonly(mpl_core_program, false), // MPL Core program (read-only)
            AccountMeta::new_readonly(system_program_id, false), // system program (read-only)
        ];
        
        let blockhash = rpc_client
            .get_latest_blockhash()
            .expect("Failed to get recent blockhash");
        
        let instruction = Instruction {
            program_id: turbin3_prereq_program,
            accounts,
            data,
        };
        
        let transaction = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&signer.pubkey()),
            &[&signer, &mint],
            blockhash,
        );
        
            println!("Sending transaction...");

            match rpc_client.send_and_confirm_transaction(&transaction) {
                Ok(sig) => {
                    println!("TX here:");
                    println!("https://explorer.solana.com/tx/{}/?cluster=devnet", sig);
                    println!("\nNFT mint address: {}", mint.pubkey());
                }
                Err(e) => {
                    println!("Transaction failed, maybe already completed: {}", e);
                }
            }

    }



    #[test]
    fn check_balance(){
        let keypair = read_keypair_file("dev-wallet.json").expect("Couldn't find the file");
        let rpc_client = RpcClient::new(RPC_URL);
        let balance = rpc_client.get_balance(&keypair.pubkey()).expect("Failed to get balance.");
        println!("Wallet: {}", keypair.pubkey());
        println!("Wallet balance: {}", balance);    
    }
}
