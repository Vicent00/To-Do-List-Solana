# Solana Todo List dApp

Una aplicación descentralizada (dApp) de lista de tareas construida en la blockchain de Solana usando Rust (smart contract) y React + TypeScript (frontend).

## 🎯 Características

- ✅ **Conectar Wallet**: Integración con Phantom wallet
- ✅ **Inicializar Lista**: Crear una lista de tareas en blockchain
- ⏳ **Agregar Tareas**: Añadir nuevas tareas (próximamente)
- ⏳ **Ver Tareas**: Listar todas las tareas guardadas (próximamente)
- ⏳ **Marcar Completadas**: Toggle de tareas completadas (próximamente)
- ⏳ **Eliminar Tareas**: Eliminar tareas de la lista (próximamente)

## 🏗️ Arquitectura

```
Solana_to_Do_list/
├── programs/
│   └── simple_todo/          # Smart Contract (Rust + Anchor)
│       ├── src/
│       │   ├── lib.rs        # Punto de entrada del programa
│       │   ├── state.rs      # Estructuras de datos (Task, TodoList)
│       │   ├── error.rs      # Códigos de error personalizados
│       │   └── instructions/ # Funciones del programa
│       │       ├── initialize.rs
│       │       ├── add_task.rs
│       │       ├── toggle_task.rs
│       │       └── delete_task.rs
│       └── Cargo.toml
│
├── simple_todo/
│   └── app/                  # Frontend (React + Vite + TypeScript)
│       ├── src/
│       │   ├── config/       # Configuración
│       │   │   ├── solana.tsx     # SolanaProvider
│       │   │   ├── anchor.ts      # Hook useProgram
│       │   │   └── constants.ts   # Constantes
│       │   ├── components/   # Componentes React
│       │   │   └── InitializeButton.tsx
│       │   ├── App.tsx       # Componente principal
│       │   └── main.tsx      # Punto de entrada
│       ├── package.json
│       └── vite.config.ts
│
└── README.md
```

## 🚀 Instalación

### Requisitos Previos

- **Node.js** 18+ y npm
- **Rust** 1.70+
- **Solana CLI** (opcional, para usar localnet)
- **Anchor CLI** 0.32.1+

### Frontend Setup

```bash
cd simple_todo/app

# Instalar dependencias
npm install

# Ejecutar en desarrollo
npm run dev

# Build para producción
npm run build
```

Accede a `http://localhost:5173`

### Smart Contract Setup

```bash
# Compilar el programa
cd programs/simple_todo
anchor build

# Deploy a localnet (requiere solana-test-validator corriendo)
anchor deploy
```

## 🔧 Tecnologías Usadas

### Frontend
- **React 19** - Framework UI
- **TypeScript** - Type safety
- **Vite** - Build tool ultra-rápido
- **@solana/web3.js** - Conexión a Solana
- **@solana/wallet-adapter-react** - Adaptador de wallets
- **@coral-xyz/anchor** - Cliente Anchor para interactuar con smart contracts

### Smart Contract
- **Rust** - Lenguaje de programación
- **Anchor Framework** - Framework para Solana programs
- **Solana Program Library (SPL)** - Librerías estándar

## 📋 Funciones del Smart Contract

| Función | Descripción | Estado |
|---------|-------------|--------|
| `initialize()` | Crear una lista de tareas vacía | ✅ Implementado |
| `add_task(title)` | Agregar una nueva tarea | ✅ Implementado |
| `toggle_task(id)` | Marcar tarea como completada/pendiente | ✅ Implementado |
| `delete_task(id)` | Eliminar una tarea | ✅ Implementado |

## 🔌 Conexión a Blockchain

La app se conecta a:
- **Localnet**: `http://127.0.0.1:8899` (desarrollo local)
- **Devnet**: `https://api.devnet.solana.com` (red de prueba pública)

Para usar localnet, inicia Solana Test Validator:

```bash
solana-test-validator
```

## 📁 IDL (Interface Definition Language)

El archivo `app/src/idl/simple_todo.json` contiene la descripción del programa, generado automáticamente por Anchor.

## 🎓 Conceptos Clave

### PDA (Program Derived Address)
Las tareas se almacenan en cuentas PDAs derivadas de:
- Seed: `"anchor"`
- Usuario (publicKey)
- Program ID

### Transacciones
Cada acción (add_task, toggle_task, etc) es una transacción firmada por el usuario a través de Phantom wallet.

### Accounts
El smart contract maneja dos tipos de cuentas:
- **TodoList**: Cuenta que almacena la lista de tareas
- **Task**: Estructura dentro de TodoList que representa una tarea individual

## 📚 Estructura de Datos

```rust
// En el blockchain
pub struct TodoList {
    pub owner: Pubkey,           // Dueño de la lista
    pub tasks: Vec<Task>,        // Vector de tareas
    pub task_count: u32,         // Contador de tareas
}

pub struct Task {
    pub id: u32,                 // ID único de la tarea
    pub title: String,           // Descripción de la tarea
    pub completed: bool,         // Estado: completada o no
}
```

## 🔐 Seguridad

- ✅ Solo el propietario puede modificar su lista de tareas
- ✅ Validación de títulos vacíos
- ✅ Límite de caracteres en títulos (200)
- ✅ Validación de IDs de tareas existentes

## 📝 Próximos Pasos

- [ ] Completar componente `AddTaskForm`
- [ ] Completar componente `TaskList`
- [ ] Agregar estilos avanzados
- [ ] Tests automatizados
- [ ] Deployment a Devnet/Mainnet

## 🤝 Contribuir

Este proyecto es educativo. Siéntete libre de hacerle fork y mejorar.

## 📄 Licencia

MIT

## 👤 Autor

**Vicent00** - [GitHub](https://github.com/Vicent00)

---

**Estado del Proyecto**: En desarrollo 🚀

Última actualización: Enero 2026
