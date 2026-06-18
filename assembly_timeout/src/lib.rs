#[cfg(test)]
mod tests {
    use mollusk_svm::Mollusk;
    use solana_account::Account;
    use solana_address::Address;
    use solana_instruction::{AccountMeta, Instruction};

    const CURRENT_SLOT: u64 = 1000;

    fn setup() -> (Mollusk, Address, Address, Account) {
        let program_id_bytes = std::fs::read("deploy/assembly_timeout-keypair.json").unwrap()[..32]
            .try_into()
            .expect("slice with incorrect length");
        let program_id = Address::new_from_array(program_id_bytes);
        let mollusk = Mollusk::new(&program_id, "deploy/assembly_timeout");

        let clock_key = Address::new_from_array([1u8; 32]);
        let mut data = vec![0u8; 40];
        data[..8].copy_from_slice(&CURRENT_SLOT.to_le_bytes());
        let clock_account = Account {
            lamports: 1,
            data,
            owner: Address::new_from_array([0u8; 32]),
            executable: false,
            rent_epoch: 0,
        };

        (mollusk, program_id, clock_key, clock_account)
    }

    fn instruction(program_id: Address, clock_key: Address, max_slot: u64) -> Instruction {
        Instruction::new_with_bytes(
            program_id,
            &max_slot.to_le_bytes(),
            vec![AccountMeta::new_readonly(clock_key, false)],
        )
    }

    #[test]
    fn succeeds_before_deadline() {
        let (mollusk, program_id, clock_key, clock_account) = setup();
        let ix = instruction(program_id, clock_key, CURRENT_SLOT + 1);
        let result =
            mollusk.process_instruction(&ix, &[(clock_key, clock_account)]);
        assert!(!result.program_result.is_err());
    }

    #[test]
    fn fails_after_deadline() {
        let (mollusk, program_id, clock_key, clock_account) = setup();
        let ix = instruction(program_id, clock_key, CURRENT_SLOT - 1);
        let result =
            mollusk.process_instruction(&ix, &[(clock_key, clock_account)]);
        assert!(result.program_result.is_err());
    }
}
