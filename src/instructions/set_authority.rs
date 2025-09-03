use pinocchio::{account_info::AccountInfo, instruction::Signer, program_error::ProgramError, *};
use pinocchio_token_2022::instructions::SetAuthority;
use pinocchio_token_2022::instructions::AuthorityType;

pub fn process_set_authority(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    
    let [current_authority, account_to_change, new_authority, token_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if instruction_data.len() < 1 {
        return Err(ProgramError::InvalidInstructionData);
    };

    if !current_authority.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    };

    if *token_program.key() != pinocchio_token_2022::ID {
        return Err(ProgramError::IncorrectProgramId);
    };

    if *account_to_change.owner() != pinocchio_token_2022::ID {
        return Err(ProgramError::InvalidAccountData);
    };

    let authority_type = match instruction_data[0] {
        0 => AuthorityType::MintTokens,
        1 => AuthorityType::FreezeAccount,
        2 => AuthorityType::AccountOwner,
        3 => AuthorityType::CloseAccount,
        _ => return Err(ProgramError::InvalidInstructionData),
    };

    let (authority_pda, authority_bump) = pubkey::find_program_address(
        &[b"authority", account_to_change.key().as_ref()],
        &crate::ID
    );

    if *current_authority.key() != authority_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    let bump_ref = &[authority_bump];
    let seeds = seeds!(
        b"authority",
        account_to_change.key().as_ref(),
        bump_ref
    );
    let signer_seeds = Signer::from(&seeds);

    SetAuthority {
        account: account_to_change,
        authority: current_authority,
        authority_type,
        new_authority: Some(new_authority.key()),
        token_program: token_program.key(),
    }.invoke_signed(&[signer_seeds])?;

    Ok(())
}