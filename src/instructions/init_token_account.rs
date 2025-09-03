use pinocchio::{account_info::AccountInfo, instruction::Signer, program_error::ProgramError, sysvars::{rent::Rent, Sysvar}, *};
use pinocchio_token_2022::instructions::{InitializeAccount3};
use pinocchio_token_2022::state::TokenAccount;
use pinocchio_system::instructions::CreateAccount;

pub fn initialize_token_account(accounts: &[AccountInfo]) -> ProgramResult {

    let [signer, mint, token_account, _system_program, token_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if !signer.is_signer() {
        return Err(ProgramError::InvalidAccountData);
    };

    if *mint.owner() != pinocchio_token_2022::ID {
        return Err(ProgramError::InvalidAccountData);
    };

    let (token_account_pda, bump) = pubkey::find_program_address(
        &[signer.key().as_ref(), mint.key().as_ref()],
        &crate::ID
    );

    if *token_account.key() != token_account_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    if token_account.data_is_empty() {
        let lamports = Rent::get()?.minimum_balance(TokenAccount::BASE_LEN);

        let bump_ref = &[bump];
        let seeds = seeds!(
            signer.key().as_ref(),
            mint.key().as_ref(),
            bump_ref
        );
        let signer_seeds = Signer::from(&seeds);

        CreateAccount {
            from: signer,
            to: token_account,
            lamports,
            space: TokenAccount::BASE_LEN as u64,
            owner: &pinocchio_token_2022::ID
        }.invoke_signed(&[signer_seeds.clone()])?;

        InitializeAccount3 {
            account: token_account,
            mint,
            owner: &token_account_pda,
            token_program: &token_program.key(),
        }.invoke()?;
    } else {
        return Err(ProgramError::AccountAlreadyInitialized);
    };

    Ok(())
}