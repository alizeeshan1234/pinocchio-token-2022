use pinocchio::{account_info::AccountInfo, instruction::Signer, program_error::ProgramError, *};
use pinocchio_token_2022::instructions::Revoke;

pub fn process_revoke(accounts: &[AccountInfo]) -> ProgramResult {
    
    let [source, authority, token_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if !authority.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    };

    if *token_program.key() != pinocchio_token_2022::ID {
        return Err(ProgramError::IncorrectProgramId);
    };

    if *source.owner() != pinocchio_token_2022::ID {
        return Err(ProgramError::InvalidAccountData);
    };

    let (authority_pda, authority_bump) = pubkey::find_program_address(
        &[b"authority", source.key().as_ref()],
        &crate::ID
    );

    if *authority.key() != authority_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    let bump_ref = &[authority_bump];
    let seeds = seeds!(
        b"authority",
        source.key().as_ref(),
        bump_ref
    );
    let signer_seeds = Signer::from(&seeds);

    Revoke {
        source,
        authority,
        token_program: token_program.key(),
    }.invoke_signed(&[signer_seeds])?;

    Ok(())
}