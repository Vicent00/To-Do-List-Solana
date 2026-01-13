import { Program, AnchorProvider } from '@coral-xyz/anchor';
import { PublicKey } from '@solana/web3.js';
import { useAnchorWallet, useConnection } from '@solana/wallet-adapter-react';
import { useMemo } from 'react';
import idlJson from '../idl/simple_todo.json';

// El ID del programa (smart contract) en Solana
export const PROGRAM_ID = new PublicKey('GTpJ1D7TtCfMVGgSqTSGuStBCgVBoMr3VqV824NoM1ub');

// Hook para obtener la instancia del programa
export const useProgram = () => {
  const { connection } = useConnection();
  const wallet = useAnchorWallet();

  const program = useMemo(() => {
    if (!wallet) return null;

    const provider = new AnchorProvider(
      connection,
      wallet,
      { commitment: 'confirmed' }
    );

    return new (Program as any)(idlJson as any, PROGRAM_ID, provider);
  }, [connection, wallet]);

  return program;
};
