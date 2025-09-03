use pinocchio::{account_info::AccountInfo, program_error::ProgramError, *};
use pinocchio_token_2022::{instructions::InitializeMint};

pub fn initialize_mint_account(accounts: &[AccountInfo]) -> ProgramResult {

    let [signer, mint, rent_sysvar, mint_authority, freeze_authority, _system_program,token_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if !signer.is_signer() {
        return Err(ProgramError::InvalidAccountData);
    };

    if !signer.is_writable() {
        return Err(ProgramError::InvalidAccountData);
    };

    InitializeMint {
        mint,
        decimals: 6,
        rent_sysvar,
        mint_authority: mint_authority.key(),
        freeze_authority: Some(freeze_authority.key()),
        token_program: token_program.key(),
    }.invoke()?;
    
    Ok(())
}
