use pinocchio::{account_info::AccountInfo, instruction::Signer, program_error::ProgramError, *};
use pinocchio_token_2022::instructions::CloseAccount;

pub fn process_close_token_account(accounts: &[AccountInfo]) -> ProgramResult {

    if accounts.len() < 4 {
        return Err(ProgramError::InvalidAccountData);
    };

    let [signer, mint, token_account, _system_program, token_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if !signer.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    };

    if token_account.data_is_empty() {
        return Err(ProgramError::InvalidAccountData);
    };

    let (token_account_pda, bump) = pubkey::find_program_address(
        &[signer.key().as_ref(), mint.key().as_ref()],
        &crate::ID
    );

    if *token_account.key() != token_account_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    let bump_ref = &[bump];
    let seeds = seeds!(
        signer.key().as_ref(),
        mint.key().as_ref(),
        bump_ref
    );
    let signer_seeds = Signer::from(&seeds);

    CloseAccount {
        account: token_account,
        destination: signer,
        authority: token_account,
        token_program: token_program.key(),
    }.invoke_signed(&[signer_seeds])?;

    Ok(())
}