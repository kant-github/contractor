import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import { CounterProgram } from "../target/types/counter_program";

describe("counter_program", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const program = anchor.workspace.CounterProgram as Program<CounterProgram>;
    const authority = provider.wallet.publicKey;

    // Derive the PDA for the counter account
    const [counterPDA, _] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("counter"), authority.toBuffer()],
        program.programId
    );

    it("Initializes the counter", async () => {
        try {
            await program.methods
                .initialize()
                .accounts({
                    counter: counterPDA,
                    authority: authority,
                    systemProgram: anchor.web3.SystemProgram.programId,
                })
                .rpc();

            const counterAccount = await program.account.counter.fetch(counterPDA);
            assert.ok(counterAccount.authority.equals(authority));
            assert.strictEqual(counterAccount.count.toNumber(), 0);
            console.log("Counter initialized successfully.");
        } catch (err) {
            console.error(err);
            throw err;
        }
    });

    it("Increments the counter", async () => {
        await program.methods
            .increment()
            .accounts({
                counter: counterPDA,
                authority: authority,
            })
            .rpc();

        const counterAccount = await program.account.counter.fetch(counterPDA);
        assert.strictEqual(counterAccount.count.toNumber(), 1);
        console.log(`Counter incremented to: ${counterAccount.count}`);
    });

    it("Decrements the counter", async () => {
        await program.methods
            .decrement()
            .accounts({
                counter: counterPDA,
                authority: authority,
            })
            .rpc();

        const counterAccount = await program.account.counter.fetch(counterPDA);
        assert.strictEqual(counterAccount.count.toNumber(), 0);
        console.log(`Counter decremented to: ${counterAccount.count}`);
    });

    it("Sets the counter to a specific value", async () => {
        const setValue = new anchor.BN(42);
        await program.methods
            .set(setValue)
            .accounts({
                counter: counterPDA,
                authority: authority,
            })
            .rpc();

        const counterAccount = await program.account.counter.fetch(counterPDA);
        assert.ok(counterAccount.count.eq(setValue));
        console.log(`Counter set to: ${counterAccount.count}`);
    });

    it("Fails to increment with wrong authority", async () => {
        const wrongAuthority = anchor.web3.Keypair.generate();
        try {
            await program.methods
                .increment()
                .accounts({
                    counter: counterPDA,
                    authority: wrongAuthority.publicKey,
                })
                .signers([wrongAuthority])
                .rpc();
            assert.fail("Should have failed with wrong authority");
        } catch (err) {
            assert.include(err.message, "ConstraintHasOne");
            console.log("Transaction failed as expected with wrong authority.");
        }
    });
});