use pinocchio::{account_info::AccountInfo, instruction::Signer, program_error::ProgramError, *};
use pinocchio_token_2022::instructions::FreezeAccount;

pub fn process_freeze_account(accounts: &[AccountInfo]) -> ProgramResult {

    let [signer, mint, freeze_authority, token_account, _system_program, token_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if !signer.is_signer() {
        return Err(ProgramError::InvalidAccountData);
    };

    if token_account.data_is_empty() || *token_account.owner() != pinocchio_token_2022::ID {
        return Err(ProgramError::InvalidAccountData);
    };

    if *mint.owner() != pinocchio_token_2022::ID {
        return Err(ProgramError::InvalidAccountData);
    };

    let (token_account_pda, _bump) = pubkey::find_program_address(
        &[signer.key().as_ref(), mint.key().as_ref()],
        &crate::ID
    );

    let (freeze_authority_pda, freeze_authority_bump) = pubkey::find_program_address(
        &[b"freeze_authority", mint.key().as_ref()],
        &crate::ID
    );

    if *token_account.key() != token_account_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    if *freeze_authority.key() != freeze_authority_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    let bump_ref = &[freeze_authority_bump];
    let seeds = seeds!(
        b"freeze_authority", 
        mint.key().as_ref(),
        bump_ref
    );
    let signer_seeds = Signer::from(&seeds);

    FreezeAccount {
        account: token_account,
        mint,
        freeze_authority,
        token_program: token_program.key(),
    }.invoke_signed(&[signer_seeds])?;

    Ok(())
}