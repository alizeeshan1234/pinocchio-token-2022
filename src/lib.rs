use pinocchio::{account_info::AccountInfo, pubkey::Pubkey, program_error::ProgramError, *};
use pinocchio_pubkey::declare_id;

entrypoint!(process_instruction);

pub mod instructions;

declare_id!("Huo4CaNcu8w1S8vJ1snVeUFS2cdwk5mN5aeJpVGHG1TQ");

#[repr(C)]
pub enum Token22Instructions {
    InitMintAccount = 0,
    InitTokenAccount = 1,
    MintTokensChecked = 2,
    BurnTokens = 3,
    CloseTokenAccount = 4,
    FreezeTokenAccount = 5,
    Approve = 6,
    Transfer = 7,
    TransferChecked = 8,
    SetAuthority = 9,
    InitMultisig = 10,
    MintTokens = 11,
    Revoke = 12,
}

impl TryFrom<&u8> for Token22Instructions{
    type Error = ProgramError;

    fn try_from(value: &u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Token22Instructions::InitMintAccount),
            1 => Ok(Token22Instructions::InitTokenAccount),
            2 => Ok(Token22Instructions::MintTokensChecked),
            3 => Ok(Token22Instructions::BurnTokens),
            4 => Ok(Token22Instructions::CloseTokenAccount),
            5 => Ok(Token22Instructions::FreezeTokenAccount),
            6 => Ok(Token22Instructions::Approve),
            7 => Ok(Token22Instructions::Transfer),
            8 => Ok(Token22Instructions::Transfer),
            9 => Ok(Token22Instructions::SetAuthority),
            10 => Ok(Token22Instructions::InitMultisig),
            11 => Ok(Token22Instructions::MintTokens),
            12 => Ok(Token22Instructions::Revoke),
            _ => Err(ProgramError::InvalidAccountData),
        }
    }
}

fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8]
) -> ProgramResult {

    let (ix_disc, instruction_data) = instruction_data.split_first().ok_or(ProgramError::InvalidInstructionData)?;

    match Token22Instructions::try_from(ix_disc)? {
        Token22Instructions::InitMintAccount => instructions::initialize_mint_account(accounts)?,
        Token22Instructions::InitTokenAccount => instructions::initialize_token_account(accounts)?,
        Token22Instructions::MintTokensChecked => instructions::process_mint_tokens_checked(accounts, instruction_data)?,
        Token22Instructions::BurnTokens => instructions::process_burn_tokens(accounts, instruction_data)?,
        Token22Instructions::CloseTokenAccount => instructions::process_close_token_account(accounts)?,
        Token22Instructions::FreezeTokenAccount => instructions::process_freeze_account(accounts)?,
        Token22Instructions::Approve => instructions::process_approve(accounts, instruction_data)?,
        Token22Instructions::Transfer => instructions::process_transfer_tokens(accounts, instruction_data)?,
        Token22Instructions::TransferChecked => instructions::process_transfer_tokens_checked(accounts, instruction_data)?,
        Token22Instructions::SetAuthority => instructions::process_set_authority(accounts, instruction_data)?,
        Token22Instructions::InitMultisig => instructions::process_initialize_multisig(accounts, instruction_data)?,
        Token22Instructions::MintTokens => instructions::process_mint_tokens(accounts, instruction_data)?,
        Token22Instructions::Revoke => instructions::process_revoke(accounts)?,
    };

    Ok(())
}

