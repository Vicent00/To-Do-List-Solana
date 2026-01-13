import { useWallet } from '@solana/wallet-adapter-react';
import { WalletMultiButton } from '@solana/wallet-adapter-react-ui';
import '@solana/wallet-adapter-react-ui/styles.css';
import { InitializeButton } from './components/InitializeButton';
import './App.css';

function App() {
  const { connected } = useWallet();

  return (
    <div className="app">
      <header>
        <h1>Todo List - Solana</h1>
        <WalletMultiButton />
      </header>
      <main>
        {!connected ? (
          <p>Conecta tu wallet para empezar</p>
        ) : (
          <div>
            <h2>Bienvenido 👋</h2>
            <InitializeButton />
            <p style={{ marginTop: '2rem', color: '#999' }}>
              Próximamente: agregar tareas y ver lista
            </p>
          </div>
        )}
      </main>
    </div>
  );
}

export default App;

