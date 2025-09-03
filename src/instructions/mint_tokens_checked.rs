use pinocchio::{account_info::AccountInfo, instruction::Signer, program_error::ProgramError, *};
use pinocchio_token::state::Mint;
use pinocchio_token_2022::instructions::MintToChecked;

pub fn process_mint_tokens_checked(accounts: &[AccountInfo], instruction_data: &[u8]) -> ProgramResult {

    if accounts.len() < 5 {
        return Err(ProgramError::InvalidAccountData);
    };

    let [signer, mint, mint_authority,token_account, _system_program, token_program] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if instruction_data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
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

    let (mint_authority_pda, mint_authority_bump) = pubkey::find_program_address(
        &[b"mint_authority", mint.key().as_ref()],
        &crate::ID
    );

    if *token_account.key() != token_account_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    if *mint_authority.key() != mint_authority_pda {
        return Err(ProgramError::InvalidAccountData);
    };

    let tokens_to_mint = u64::from_le_bytes(
        instruction_data[0..8].try_into().map_err(|_| ProgramError::InvalidInstructionData)?
    );

    let mint_account = Mint::from_account_info(mint)?;

    let bump_ref = &[mint_authority_bump];
    let seeds = seeds!(
        b"mint_authority", 
        mint.key().as_ref(),
        bump_ref
    );
    let signer_seeds = Signer::from(&seeds);

    MintToChecked {
        mint,
        account: token_account,
        mint_authority: mint_authority,
        amount: tokens_to_mint,
        decimals: mint_account.decimals(),
        token_program: token_program.key(),
    }.invoke_signed(&[signer_seeds])?;

    Ok(())
}