import * as anchor from "@coral-xyz/anchor";
import { Program, BN } from "@coral-xyz/anchor";
import { StakingProject } from "../target/types/staking_project";
import {
    getOrCreateAssociatedTokenAccount,
    getAssociatedTokenAddressSync,
    createAssociatedTokenAccountInstruction,
    createMint,
    mintTo,
    ASSOCIATED_TOKEN_PROGRAM_ID,
    TOKEN_2022_PROGRAM_ID,
    TOKEN_PROGRAM_ID,
    getAccount,
} from "@solana/spl-token";
import { PublicKey, SystemProgram, TransactionInstruction, LAMPORTS_PER_SOL, TransactionConfirmationStrategy,  } from "@solana/web3.js";
import { program } from "@coral-xyz/anchor/dist/cjs/native/system";
import { VAULT_CONFIG_SEED, AUTHORITY_SEED, PAUSE_SEED, VAULT_SEED, STAKER_INFO_SEED, VAULT_SOL_SEED } from "./constant";
import { assert } from "chai";

describe("staking-project", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env()
  anchor.setProvider(provider);

  const program = anchor.workspace.stakingProject as Program<StakingProject>;
  const admin = provider.wallet as anchor.Wallet;
  const user1 = anchor.web3.Keypair.generate();
  const user2 = anchor.web3.Keypair.generate();
  const rps = 1000; // reward per second

  let authorityPda: PublicKey;
  let pausePda: PublicKey;
  let vault_configPda: PublicKey;
  let vaultPda: PublicKey;
  let vaultSolPda: PublicKey;
  let userAta: PublicKey;
  let vaultAta: PublicKey;
  let mint: PublicKey;
  before(async () => {
    // Add your setup here.
    console.log("Admin:", admin.publicKey.toBase58());
    console.log("User1:", user1.publicKey.toBase58());
    console.log("User2:", user2.publicKey.toBase58());
    authorityPda = PublicKey.findProgramAddressSync(
      [Buffer.from(AUTHORITY_SEED)],
      program.programId
    )[0];

    pausePda = PublicKey.findProgramAddressSync(
      [Buffer.from(PAUSE_SEED)],
      program.programId
    )[0];
    
    vault_configPda = PublicKey.findProgramAddressSync(
      [Buffer.from(VAULT_CONFIG_SEED)],
      program.programId
    )[0];

    vaultPda = PublicKey.findProgramAddressSync(
      [Buffer.from(VAULT_SEED)],
      program.programId
    )[0];

    vaultSolPda = PublicKey.findProgramAddressSync(
      [Buffer.from(VAULT_SOL_SEED)],
      program.programId
    )[0];
     mint = await createMint(provider.connection, provider.wallet.payer, provider.wallet.publicKey, null, 6);
    console.log("Mint Address:", mint.toBase58());
    

    // const sig = await provider.connection.requestAirdrop(
    //   user1.publicKey,
    //   2 * LAMPORTS_PER_SOL   
    // );
    // await provider.connection.confirmTransaction(sig, "processed");
    // const balance = await provider.connection.getBalance(user1.publicKey);
    // console.log("Airdrop 2 SOL to", admin.publicKey.toBase58(), "=> balance:", balance / LAMPORTS_PER_SOL);
    
    // for (let kp of [admin, user1, user2]) {
    //   const sig = await provider.connection.requestAirdrop(
    //     kp.publicKey,
    //     1 * LAMPORTS_PER_SOL   
    //   );
    //   await provider.connection.confirmTransaction(sig, "processed");
    //   const balance = await provider.connection.getBalance(kp.publicKey);
    //   console.log("Airdrop 1 SOL to", kp.publicKey.toBase58(), "=> balance:", balance / LAMPORTS_PER_SOL);
    //   await new Promise(res => setTimeout(res, 1500)); // nghỉ 1.5s
    // }


    // await new Promise(res => setTimeout(res, 60000)); // nghỉ 10s
    // console.log("Admin Balance:", await provider.connection.getBalance(admin.publicKey) / LAMPORTS_PER_SOL);
    // console.log("User1 Balance:", await provider.connection.getBalance(user1.publicKey) / LAMPORTS_PER_SOL);
    // console.log("User2 Balance:", await provider.connection.getBalance(user2.publicKey) / LAMPORTS_PER_SOL);
  });
  it("Is initialized!", async () => {
    // Add your test here.
    try {
      const authority = await program.account.authority.fetch(authorityPda);
      console.log("Admin:", authority.admin.toBase58());
    } catch (error) {
      const tx = await program.methods
      .initialize()
      .accounts({
        signer: admin.publicKey,
        authority: authorityPda,
        pause: pausePda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
      console.log("Your transaction signature", tx);
      const authority = await program.account.authority.fetch(authorityPda);
      console.log("Admin:", authority.admin.toBase58());
    }
    
  });
  
  it("Is Created Vault!", async () => {
    //Unauthorized:
    let vaultConfig;
    let vault;
    // try {
    //   const tx = await program.methods
    //   .createVault(new BN(rps))
    //   .accounts({
    //     signer: user1.publicKey,
    //     authority: authorityPda,
    //     vaultConfig: vault_configPda,
    //     vault: vaultPda,
    //     systemProgram: SystemProgram.programId,
    //   })
    //   .signers([user1])
    //   .rpc();
    // } catch (error) {
    //   console.log(JSON.stringify(error));
    //   assert.include(JSON.stringify(error), "IncorrectAuthority");
    // }


    //Happy Case:
    try {
      vaultConfig = await program.account.vaultConfig.fetch(vault_configPda);
      vault = await program.account.vault.fetch(vaultPda);
    } catch (error) {
      const tx = await program.methods
      .createVault(new BN(2000))
      .accounts({
        signer: admin.publicKey,
        authority: authorityPda,
        vaultConfig: vault_configPda,
        vault: vaultPda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
      console.log("Your transaction signature", tx);
      vault = await program.account.vault.fetch(vaultPda);
      vaultConfig = await program.account.vaultConfig.fetch(vault_configPda);
    }
    console.log("Vault Config:");
    console.log("   rps: ", vaultConfig.rps.toNumber());
    console.log("Vault: ");
    console.log("   totalStaked: ", vault.totalStaked.toNumber());
    console.log("   globalIndex: ", vault.globalIndex);
    console.log("   lastUpdated: ", vault.lastUpdated.toNumber());

    
  });

  it.skip("Is Paused and Unpaused!", async () => {
    //Unauthorized:
    try {
      const tx = await program.methods
      .pause(true)
      .accounts({
        signer: user1.publicKey,
        authority: authorityPda,
        pauseState: pausePda,
        systemProgram: SystemProgram.programId,
      })
      .signers([user1])
      .rpc();
    }
    catch (error) {
      // console.log(JSON.stringify(error));
      assert.include(JSON.stringify(error), "IncorrectAuthority");
    };
    //Happy Case:
    const tx = await program.methods
    .pause(true)
    .accounts({
      signer: admin.publicKey,
      authority: authorityPda,
      pause: pausePda,
      systemProgram: SystemProgram.programId,
    })
    .rpc();
    console.log("Your transaction signature", tx);
    const pauseState1 = await program.account.pauseState.fetch(pausePda);
    console.log("Pause State:", pauseState1.isPaused);

    const tx2 = await program.methods
    .pause(false)
    .accounts({
      signer: admin.publicKey,
      authority: authorityPda,
      pause: pausePda,
      systemProgram: SystemProgram.programId,
    })
    .rpc();
    console.log("Your transaction signature", tx2);
    const pauseState2 = await program.account.pauseState.fetch(pausePda);
    console.log("Pause State:", pauseState2.isPaused);
    
  });  

  it.skip("Query APR!", async () => {  
    const apr: number = await program.methods.queryApr()
    .accounts({
      vaultConfig: vault_configPda,
      vault: vaultPda,
    })
    .view();
    // console.log(apr);
    console.log("APR = ", apr * 100, "%");
  });

  it.skip("Update Vault!", async () => {  
    const tx = await program.methods
    .updateVault(new BN(rps))
    .accounts({
      signer: admin.publicKey,
    })
    .rpc();
    console.log("Your transaction signature", tx);
    let vaultConfig = await program.account.vaultConfig.fetch(vault_configPda);
    let vault = await program.account.vault.fetch(vaultPda);
    console.log("Vault Config:");
    console.log("   rps: ", vaultConfig.rps.toNumber());
    console.log("Vault Balance:", await provider.connection.getBalance(vault_configPda) / LAMPORTS_PER_SOL);
  });

  it.skip("Test Stake and Unstake Flow!", async () => {
    // console.log("Vault Balance Before Stake:", await provider.connection.getBalance(vaultSolPda));
    const staker_infoPda_admin = PublicKey.findProgramAddressSync(
        [Buffer.from(STAKER_INFO_SEED), admin.publicKey.toBuffer()],
        program.programId
      )[0]; 

    let stakerInfo = await program.account.stakerInfo.fetch(staker_infoPda_admin);
    let vault = await program.account.vault.fetch(vaultPda);
    console.log("Staker Info Before Stake:");
    console.log("   amount: ", stakerInfo.amount.toNumber());
    console.log("   index: ", stakerInfo.index);
    console.log("   pendingReward: ", stakerInfo.pendingReward.toNumber());
    console.log("Last updated Vault:", vault.lastUpdated.toNumber());
    let originalReward = stakerInfo.pendingReward.toNumber();
    await program.methods
    .stake(new BN(1 * LAMPORTS_PER_SOL))
    .accounts({
      user: admin.publicKey,
    })
    .rpc();
    //wait 5 seconds
    
    stakerInfo = await program.account.stakerInfo.fetch(staker_infoPda_admin);
    console.log("Staker Info After Stake 1 SOL:");
    console.log("   amount: ", stakerInfo.amount.toNumber());
    console.log("   index: ", stakerInfo.index);
    console.log("   pendingReward: ", stakerInfo.pendingReward.toNumber());
    
    await new Promise(res => setTimeout(res, 5000));
    await program.methods
    .unstake(new BN(4 * LAMPORTS_PER_SOL))
    .accounts({
      user: admin.publicKey,
    })
    .rpc();
    
    vault = await program.account.vault.fetch(vaultPda);
    stakerInfo = await program.account.stakerInfo.fetch(staker_infoPda_admin);
    console.log("Reward after 5s:", stakerInfo.pendingReward.toNumber() - originalReward);
    console.log("Staker Info After Unstake All:");
    console.log("   amount: ", stakerInfo.amount.toNumber());
    console.log("   index: ", stakerInfo.index);
    console.log("   pendingReward: ", stakerInfo.pendingReward.toNumber());
    console.log("Last updated Vault:", vault.lastUpdated.toNumber());
  });
  it.skip("Claim With Sol!", async () => {
    await program.methods
    .stake(new BN(0))
    .accounts({
      user: admin.publicKey,
    })
    .rpc();

    const staker_infoPda_admin = PublicKey.findProgramAddressSync(
        [Buffer.from(STAKER_INFO_SEED), admin.publicKey.toBuffer()],
        program.programId
      )[0]; 
    let stakerInfo = await program.account.stakerInfo.fetch(staker_infoPda_admin);
    console.log("Pending Reward Before Claim:", stakerInfo.pendingReward.toNumber());
    console.log("Vault SOL Balance Before Claim:", await provider.connection.getBalance(vaultSolPda));
    let balance = await provider.connection.getBalance(admin.publicKey);
    console.log("Admin Balance Before Claim:", balance );
    const tx = await program.methods
    .claimWithSol()
    .accounts({
      user: admin.publicKey,
    })
    .rpc();
    console.log("Your transaction signature", tx);
    console.log("Admin Balance After Claim:", await provider.connection.getBalance(admin.publicKey) - balance );
  });

  it("Claim With Token!", async () => {
    // let presaleAta  = getAssociatedTokenAddressSync(mint, presale, true);
    // const createPresaleAtaIx =  createAssociatedTokenAccountInstruction(
    //     provider.wallet.publicKey, // payer
    //     presaleAta,                 // ata address
    //     presale,                   // owner (pda)
    //     presaleInfo.paymentMint,                 // mint
    //     TOKEN_PROGRAM_ID,
    //     ASSOCIATED_TOKEN_PROGRAM_ID
    //   );
    // let userAta  = getAssociatedTokenAddressSync(presaleInfo.paymentMint, provider.publicKey, true);
    // const createUserAtaIx = createAssociatedTokenAccountInstruction(
    //     provider.wallet.publicKey, // payer
    //     userAta,                 // ata address
    //     provider.publicKey,                   // owner (pda)
    //     presaleInfo.paymentMint,                 // mint
    //     TOKEN_PROGRAM_ID,
    //     ASSOCIATED_TOKEN_PROGRAM_ID
    //   );
    // await provider.sendAndConfirm(new anchor.web3.Transaction().add(createPresaleAtaIx, createUserAtaIx));
    
    let userAta = getAssociatedTokenAddressSync(mint, admin.publicKey, true);
    const createUserAtaIx = createAssociatedTokenAccountInstruction(
        provider.wallet.publicKey, // payer
        userAta,                 // ata address
        admin.publicKey,                   // owner (pda)
        mint,                 // mint
        TOKEN_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      );
    let vaultAta = getAssociatedTokenAddressSync(mint, vault_configPda, true);
    const createVaultAtaIx = createAssociatedTokenAccountInstruction(
        provider.wallet.publicKey, // payer
        vaultAta,                 // ata address
        vault_configPda,                   // owner (pda)
        mint,                 // mint
        TOKEN_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      );
    await provider.sendAndConfirm(new anchor.web3.Transaction().add(createUserAtaIx, createVaultAtaIx));
    console.log("User ATA =", userAta.toBase58());
    console.log("Vault ATA =", vaultAta.toBase58());
    //create mint
    await mintTo(
      provider.connection,
      admin.payer,             // payer
      mint,                    // mint public key
      vaultAta,                 // destination ATA
      admin.publicKey,         // mint authority
      1_000_000_000,           // amount
      [],                      // multi-signers nếu có
      undefined,               // confirm options
      TOKEN_PROGRAM_ID   // <-- bắt buộc
    );
    let vaultTokenAccount = await getAccount(
      provider.connection,
      vaultAta,
      undefined,
      TOKEN_PROGRAM_ID
    );
    let userTokenAccount = await getAccount(
      provider.connection,
      userAta,
      undefined,
      TOKEN_PROGRAM_ID
    );
    console.log("Vault Token Account Balance Before Mint:", Number(vaultTokenAccount.amount));
    console.log("User Token Account Balance Before Mint:", Number(userTokenAccount.amount));

    //mint some tokens to vault token account
    

    //create user token account

    //update vault to use token mint
    await program.methods
    .stake(new BN(0))
    .accounts({
      user: admin.publicKey,
    })
    .rpc();

    //claim with token
    let staker_infoPda_admin = PublicKey.findProgramAddressSync(
        [Buffer.from(STAKER_INFO_SEED), admin.publicKey.toBuffer()],
        program.programId
      )[0]; 
    let stakerInfo = await program.account.stakerInfo.fetch(staker_infoPda_admin);
    console.log("Pending Reward Before Claim:", stakerInfo.pendingReward.toNumber());
    
    const tx2 = await program.methods
    .claimWithSpl()
    .accounts({
      user: admin.publicKey,
      userAta,
      vaultAta,
      rewardMint: mint,
      tokenProgram: TOKEN_PROGRAM_ID,
      associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,  
    })
    .rpc();
    stakerInfo = await program.account.stakerInfo.fetch(staker_infoPda_admin);
    console.log("Pending Reward After Claim:", stakerInfo.pendingReward.toNumber());
    console.log("Your transaction signature", tx2);
    vaultTokenAccount = await getAccount(
      provider.connection,
      vaultAta,
      undefined,
      TOKEN_PROGRAM_ID
    );
    userTokenAccount = await getAccount(
      provider.connection,
      userAta,
      undefined,
      TOKEN_PROGRAM_ID
    );
    console.log("Vault Token Account Balance After Mint:", Number(vaultTokenAccount.amount));
    console.log("User Token Account Balance After Mint:", Number(userTokenAccount.amount));
  });
});
