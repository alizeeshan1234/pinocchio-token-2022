use pinocchio::{account_info::AccountInfo, instruction::Signer, program_error::ProgramError, sysvars::{rent::Rent, Sysvar}, *};
use pinocchio_token_2022::instructions::InitializeMultisig2;
use pinocchio_token_2022::state::Multisig;
use pinocchio_system::instructions::CreateAccount;
use solana_sdk::pubkey::Pubkey;

pub fn process_initialize_multisig(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    
    if accounts.len() < 4 {
        return Err(ProgramError::InvalidAccountData);
    };

    let (core_accounts, signer_accounts) = accounts.split_at(4);
    let [payer, multisig_account, _system_program, token_program] = core_accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if instruction_data.len() < 2 {
        return Err(ProgramError::InvalidInstructionData);
    };

    if !payer.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    };

    if *token_program.key() != pinocchio_token_2022::ID {
        return Err(ProgramError::IncorrectProgramId);
    };

    let m = instruction_data[0];
    
    let num_signers = instruction_data[1] as usize;
    
    if num_signers == 0 || num_signers > 11 || instruction_data.len() < 2 + (num_signers * 32) {
        return Err(ProgramError::InvalidInstructionData);
    };

    if signer_accounts.len() < num_signers {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let signers: Vec<&AccountInfo> = signer_accounts.iter().take(num_signers).collect();

    let mut signer_keys = Vec::with_capacity(num_signers);
    for i in 0..num_signers {
        let start = 2 + (i * 32);
        let end = start + 32;
        let pubkey_bytes: [u8; 32] = instruction_data[start..end]
            .try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?;
        signer_keys.push(Pubkey::new_from_array(pubkey_bytes));
    }

    let (multisig_pda, multisig_bump) = pubkey::find_program_address(
        &[b"multisig", payer.key().as_ref()],
        &crate::ID
    );

    if *multisig_account.key() != multisig_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    if multisig_account.data_is_empty() {
        let lamports = Rent::get()?.minimum_balance(Multisig::LEN);

        let bump_ref = &[multisig_bump];
        let seeds = seeds!(
            b"multisig",
            payer.key().as_ref(),
            bump_ref
        );
        let signer_seeds = Signer::from(&seeds);

        CreateAccount {
            from: payer,
            to: multisig_account,
            lamports,
            space: Multisig::LEN as u64,
            owner: &pinocchio_token_2022::ID
        }.invoke_signed(&[signer_seeds.clone()])?;

        InitializeMultisig2 {
            multisig: multisig_account,
            signers: &signers,
            m,
            token_program: token_program.key(),
        }.invoke()?;

    } else {
        return Err(ProgramError::AccountAlreadyInitialized);
    };

    Ok(())
}