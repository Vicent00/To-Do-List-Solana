import { useState } from 'react';
import { useWallet } from '@solana/wallet-adapter-react';
import { useProgram } from '../config/anchor';
import { SystemProgram, PublicKey } from '@solana/web3.js';

export const InitializeButton = () => {
  const { publicKey } = useWallet();
  const program = useProgram();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState(false);

  const handleInitialize = async () => {
    if (!publicKey || !program) {
      setError('Wallet no conectada');
      return;
    }

    setLoading(true);
    setError(null);
    setSuccess(false);

    try {
      // Crear una nueva cuenta PDA para la lista de tareas
      const [todoListPda] = await PublicKey.findProgramAddress(
        [Buffer.from('anchor'), publicKey.toBuffer()],
        program.programId
      );

      // Llamar a la función initialize del smart contract
      await program.methods
        .initialize()
        .accounts({
          todoList: todoListPda,
          user: publicKey,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      setSuccess(true);
      console.log('Lista de tareas inicializada:', todoListPda.toString());
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Error desconocido');
      console.error('Error al inicializar:', err);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div>
      <button
        onClick={handleInitialize}
        disabled={loading || !publicKey}
        style={{ padding: '10px 20px', fontSize: '1rem' }}
      >
        {loading ? 'Inicializando...' : 'Inicializar Lista de Tareas'}
      </button>
      {error && <p style={{ color: 'red' }}>❌ {error}</p>}
      {success && <p style={{ color: 'green' }}>✅ Lista de tareas inicializada</p>}
    </div>
  );
};
