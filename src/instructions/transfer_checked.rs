use pinocchio::{account_info::AccountInfo, program_error::ProgramError, instruction::Signer, *};
use pinocchio_token_2022::instructions::TransferChecked;
use pinocchio_token::state::Mint;

pub fn process_transfer_tokens_checked(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {

    let [signer, from_token_account, to_token_account, mint, token_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if instruction_data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    };

    if !signer.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    };

    if *token_program.key() != pinocchio_token_2022::ID {
        return Err(ProgramError::IncorrectProgramId);
    };

    if *mint.owner() != pinocchio_token_2022::ID {
        return Err(ProgramError::InvalidAccountData);
    };

    let (from_token_account_pda, from_bump) = pubkey::find_program_address(
        &[b"from_token_account", signer.key().as_ref(), mint.key().as_ref()],
        &crate::ID
    );

    let (to_token_account_pda, _to_bump) = pubkey::find_program_address(
        &[b"to_token_account", mint.key().as_ref()],
        &crate::ID
    );

    if *from_token_account.key() != from_token_account_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    if *to_token_account.key() != to_token_account_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    let amount_to_transfer = u64::from_le_bytes(
        instruction_data[0..8].try_into().map_err(|_| ProgramError::InvalidInstructionData)?
    );

    let mint_account = Mint::from_account_info(mint)?;

    let bump_ref = &[from_bump];
    let seeds = seeds!(
        b"from_token_account",
        signer.key().as_ref(),
        mint.key().as_ref(),
        bump_ref
    );
    let signer_seeds = Signer::from(&seeds);

    TransferChecked {
        from: from_token_account,
        mint,
        to: to_token_account,
        authority: from_token_account, 
        amount: amount_to_transfer,
        decimals: mint_account.decimals(),
        token_program: token_program.key(),
    }.invoke_signed(&[signer_seeds])?;

    Ok(())
}