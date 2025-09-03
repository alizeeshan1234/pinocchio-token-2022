use pinocchio::{account_info::AccountInfo, instruction::Signer, program_error::ProgramError, *};
use pinocchio_token_2022::instructions::Approve;

pub fn process_approve(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {
    let [signer, mint, token_account, delegate_account, token_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if !signer.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let (token_account_pda, bump) = pubkey::find_program_address(
        &[signer.key().as_ref(), mint.key().as_ref()],
        &crate::ID,
    );

    if *token_account.key() != token_account_pda {
        return Err(ProgramError::InvalidAccountData);
    }

    if instruction_data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    }
    let amount = u64::from_le_bytes(
        instruction_data[0..8].try_into().map_err(|_| ProgramError::InvalidInstructionData)?
    );

    let bump_ref = [bump];
    let seeds = seeds!(
        signer.key().as_ref(), 
        mint.key().as_ref(), 
        &bump_ref
    );
    let signer_seeds = Signer::from(&seeds);

    Approve {
        source: token_account,
        delegate: delegate_account,
        authority: token_account,
        amount,
        token_program: token_program.key(),
    }.invoke_signed(&[signer_seeds])?; 

    Ok(())
}
