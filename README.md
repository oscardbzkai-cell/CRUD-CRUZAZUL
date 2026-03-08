# Tienda de Jerseys Cruz Azul - Solana/Anchor

Un programa inteligente (Smart Contract) construido en Solana usando el framework Anchor para gestionar una tienda descentralizada de jerseys del Cruz Azul. Implementa operaciones CRUD completas para administrar inventario de jerseys.

## Tabla de Contenidos

- [Características](#características)
- [Requisitos Previos](#requisitos-previos)
- [Instalación](#instalación)
- [Uso](#uso)
- [Estructura del Proyecto](#estructura-del-proyecto)
- [Instrucciones Disponibles](#instrucciones-disponibles)
- [Errores](#errores)
- [Ejemplos de Uso](#ejemplos-de-uso)
- [Notas Importantes](#notas-importantes)
- [Contribuir](#contribuir)

## Características

- Crear Tienda: Inicializa una nueva tienda de jerseys
- Agregar Jerseys: Agrega nuevos modelos de jerseys con talla y precio
- Actualizar Jerseys: Modifica precio o stock de jerseys existentes
- Eliminar Jerseys: Remueve jerseys del inventario
- Ver Inventario: Consulta todos los jerseys disponibles
- Seguridad: Solo el propietario puede modificar la tienda
- Límite de Inventario: Máximo 20 jerseys por tienda (optimizado para PDAs)

## Requisitos Previos

### Rust 1.70+
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Solana CLI 1.18+
```bash
sh -c "$(curl -sSfL https://release.solana.com/v1.18.0/install)"
```

### Anchor CLI 0.29+
```bash
cargo install --git https://github.com/coral-xyz/anchor --tag v0.29.0 anchor-cli --locked
```

### Node.js 16+ (opcional, para pruebas)
```bash
node --version
```

## Instalación

### 1. Clona o crea el proyecto

```bash
# Si clonaste el repositorio
git clone <tu-repo>
cd tienda-jerseys-cruz-azul

# O crea uno nuevo con Anchor
anchor init tienda-jerseys-cruz-azul
cd tienda-jerseys-cruz-azul
```

### 2. Configura Anchor

Edita `Anchor.toml`:

```toml
[package]
name = "tienda_jerseys_cruz_azul"
version = "0.1.0"
description = "Tienda descentralizada de jerseys del Cruz Azul"
edition = "2021"

[provider]
cluster = "localnet"
wallet = "~/.config/solana/id.json"

[programs.localnet]
tienda_jerseys_cruz_azul = "TU_ID_DE_PROGRAMA"

[scripts]
test = "yarn run ts-mocha --timeout 1000000 tests/**/*.ts"
```

### 3. Reemplaza el código

Copia el contenido de `lib.rs` en `programs/tienda_jerseys_cruz_azul/src/lib.rs`

### 4. Instala dependencias

```bash
# Con npm
npm install

# O con yarn
yarn install
```

### 5. Construye el proyecto

```bash
anchor build
```

## Uso

### Ejecutar pruebas

```bash
# En red local
anchor test

# O específicamente sin validador local
anchor test --skip-local-validator
```

### Desplegar en desarrollo

```bash
# Inicia un validador local
solana-test-validator

# En otra terminal, despliega
anchor deploy
```

### Desplegar en Testnet

```bash
# Configura la billetera y el cluster
solana config set --url https://api.testnet.solana.com

# Genera o configura tu keypair
solana-keygen generate --outfile ~/.config/solana/id.json

# Solicita SOL del faucet
solana airdrop 2

# Actualiza Anchor.toml
# [provider]
# cluster = "testnet"

# Despliega
anchor deploy
```

## Estructura del Proyecto

```
tienda-jerseys-cruz-azul/
├── programs/
│   └── tienda_jerseys_cruz_azul/
│       └── src/
│           └── lib.rs              # Código principal del programa
├── tests/
│   └── tienda-jerseys-cruz-azul.ts # Pruebas del programa
├── Anchor.toml                      # Configuración de Anchor
├── Cargo.toml                       # Dependencias de Rust
├── package.json                     # Dependencias de Node.js
└── README.md                        # Este archivo
```

## Instrucciones Disponibles

### 1. crear_tienda

**Descripción**: Inicializa una nueva tienda de jerseys

**Parámetros**:
- `nombre` (String): Nombre de la tienda (máximo 50 caracteres)

**Ejemplo**:
```typescript
// En TypeScript
const tx = await program.methods
  .crearTienda("Cruz Azul Store Oficial")
  .accounts({
    tienda: tiendaPDA,
    owner: billetera.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .rpc();
```

---

### 2. agregar_jersey

**Descripción**: Agrega un nuevo modelo de jersey al inventario

**Parámetros**:
- `modelo` (String): Nombre del modelo (ej: "Home 2024", "Visitante", "Tercero")
- `talla` (String): Talla del jersey (XS, S, M, L, XL, XXL)
- `precio` (u64): Precio en lamports (1 SOL = 1,000,000,000 lamports)
- `stock` (u32): Cantidad disponible

**Ejemplo**:
```typescript
await program.methods
  .agregarJersey(
    "Local 2024",
    "L",
    1000000000, // 1 SOL
    50
  )
  .accounts({
    tienda: tiendaPDA,
    owner: billetera.publicKey,
  })
  .rpc();
```

---

### 3. actualizar_jersey

**Descripción**: Actualiza el precio o stock de un jersey existente

**Parámetros**:
- `modelo` (String): Modelo del jersey a actualizar
- `talla` (String): Talla del jersey
- `nuevo_precio` (Option<u64>): Nuevo precio (null si no cambiar)
- `nuevo_stock` (Option<u32>): Nuevo stock (null si no cambiar)

**Ejemplo**:
```typescript
await program.methods
  .actualizarJersey(
    "Local 2024",
    "L",
    { some: new BN(1500000000) }, // Nuevo precio: 1.5 SOL
    { some: 45 } // Nuevo stock: 45
  )
  .accounts({
    tienda: tiendaPDA,
    owner: billetera.publicKey,
  })
  .rpc();
```

---

### 4. eliminar_jersey

**Descripción**: Elimina un jersey del inventario

**Parámetros**:
- `modelo` (String): Modelo del jersey a eliminar
- `talla` (String): Talla del jersey

**Ejemplo**:
```typescript
await program.methods
  .eliminarJersey("Local 2024", "L")
  .accounts({
    tienda: tiendaPDA,
    owner: billetera.publicKey,
  })
  .rpc();
```

---

### 5. ver_inventario

**Descripción**: Consulta y muestra todos los jerseys en la tienda

**Parámetros**: Ninguno

**Ejemplo**:
```typescript
await program.methods
  .verInventario()
  .accounts({
    tienda: tiendaPDA,
  })
  .rpc();
```

## Errores

| Código | Mensaje | Causa |
|--------|---------|-------|
| `JerseyNoEncontrado` | El jersey no existe en la tienda | Intentaste actualizar/eliminar un jersey que no está en el inventario |
| `TiendaLlena` | La tienda ya no tiene espacio para más jerseys | Intentaste agregar más de 20 jerseys |

## Ejemplos de Uso

### Flujo Completo

```typescript
// 1. Crear tienda
await program.methods
  .crearTienda("Mi Tienda Cruz Azul")
  .accounts({ /* ... */ })
  .rpc();

// 2. Agregar jerseys
await program.methods
  .agregarJersey("Local 2024", "M", 1000000000, 100)
  .accounts({ /* ... */ })
  .rpc();

await program.methods
  .agregarJersey("Visitante 2024", "L", 1000000000, 80)
  .accounts({ /* ... */ })
  .rpc();

// 3. Ver inventario
await program.methods
  .verInventario()
  .accounts({ /* ... */ })
  .rpc();

// 4. Actualizar precio
await program.methods
  .actualizarJersey("Local 2024", "M", { some: new BN(1500000000) }, null)
  .accounts({ /* ... */ })
  .rpc();

// 5. Eliminar jersey
await program.methods
  .eliminarJersey("Visitante 2024", "L")
  .accounts({ /* ... */ })
  .rpc();
```

## Notas Importantes

### Seguridad

- Solo el propietario (owner) de la tienda puede modificar el inventario
- El programa verifica la firma del propietario en cada operación
- Las tiendas se crean como PDAs (Program Derived Accounts) para garantizar unicidad

### Límites de Almacenamiento

- Máximo 20 jerseys por tienda (optimizado para no exceder 10KB)
- Nombre máximo: 50 caracteres
- Modelo máximo: 50 caracteres
- Talla máxima: 5 caracteres (XS, S, M, L, XL, XXL)

### Costos de Gas

- Crear tienda: ~0.002 SOL (exento de renta)
- Cada operación: ~0.00025 SOL (variable según la red)

### PDAs (Cuentas Derivadas del Programa)

Las tiendas se derivan de:
```
seeds = [b"tienda_jerseys_ca", clave_pública_del_propietario]
```

Esto garantiza una dirección única y determinística por propietario.

## Contribuir

Las contribuciones son bienvenidas. Por favor:

1. Haz un fork del repositorio
2. Crea una rama para tu característica (`git checkout -b feature/nueva-caracteristica`)
3. Commit tus cambios (`git commit -m 'Agrega nueva característica'`)
4. Push a la rama (`git push origin feature/nueva-caracteristica`)
5. Abre un Pull Request

## Licencia

Este proyecto está bajo licencia MIT. Ver `LICENSE` para más detalles.

## Soporte

¿Preguntas o problemas?

- Documentación de Anchor: https://docs.rs/anchor-lang/
- Documentación de Solana: https://docs.solana.com/
- Discord de Solana: https://discord.gg/solana
- Para soporte directo, abre un issue en este repositorio

## Próximas Mejoras Planeadas

- Sistema de compras de jerseys
- Historial de transacciones
- Descuentos y promociones
- Sistema de calificaciones
- Integración con Metaplex para NFTs de jerseys

## Autores

Desarrollado por: [Tu Nombre]
Fecha: 2026

Hecho con amor para la comunidad de Solana
