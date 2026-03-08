use anchor_lang::prelude::*;

// ID del programa (Asegúrate de que coincida con tu Anchor.toml)
declare_id!("BmHtKvspPETdjYKUz2iKJndgoQS27ZXjPMVVdprnp7NS");

#[program]
pub mod tienda_jerseys_cruz_azul {
    use super::*;

    // 1. INICIALIZAR TIENDA
    pub fn crear_tienda(ctx: Context<CrearTienda>, nombre: String) -> Result<()> {
        let tienda = &mut ctx.accounts.tienda;
        tienda.nombre = nombre;
        tienda.owner = ctx.accounts.owner.key();
        tienda.inventario = Vec::new();
        msg!("Tienda de Jerseys '{}' creada exitosamente", tienda.nombre);
        Ok(())
    }

    // 2. AGREGAR (CREATE)
    pub fn agregar_jersey(
        ctx: Context<GestionTienda>,
        modelo: String,
        talla: String,
        precio: u64,
        stock: u32,
    ) -> Result<()> {
        let tienda = &mut ctx.accounts.tienda;
        
        // Verificamos si hay espacio en el Vec (limite definido en InitSpace)
        require!(tienda.inventario.len() < 20, ErrorCode::TiendaLlena);

        let nuevo_jersey = Jersey {
            modelo,
            talla,
            precio,
            stock,
        };

        tienda.inventario.push(nuevo_jersey);
        msg!("Jersey agregado: {} (Talla: {})", 
            tienda.inventario.last().unwrap().modelo,
            tienda.inventario.last().unwrap().talla);
        Ok(())
    }

    // 3. ACTUALIZAR (UPDATE)
    pub fn actualizar_jersey(
        ctx: Context<GestionTienda>,
        modelo: String,
        talla: String,
        nuevo_precio: Option<u64>,
        nuevo_stock: Option<u32>,
    ) -> Result<()> {
        let tienda = &mut ctx.accounts.tienda;
        
        let jersey = tienda.inventario.iter_mut()
            .find(|j| j.modelo == modelo && j.talla == talla)
            .ok_or(ErrorCode::JerseyNoEncontrado)?;

        if let Some(p) = nuevo_precio { jersey.precio = p; }
        if let Some(s) = nuevo_stock { jersey.stock = s; }

        msg!("Jersey '{}' (Talla: {}) actualizado.", modelo, talla);
        Ok(())
    }

    // 4. ELIMINAR (DELETE)
    pub fn eliminar_jersey(ctx: Context<GestionTienda>, modelo: String, talla: String) -> Result<()> {
        let tienda = &mut ctx.accounts.tienda;

        let pos = tienda.inventario.iter()
            .position(|j| j.modelo == modelo && j.talla == talla)
            .ok_or(ErrorCode::JerseyNoEncontrado)?;

        tienda.inventario.swap_remove(pos);
        msg!("Jersey '{}' (Talla: {}) eliminado del inventario.", modelo, talla);
        Ok(())
    }

    // 5. VER INVENTARIO (READ/LOG)
    pub fn ver_inventario(ctx: Context<VerTienda>) -> Result<()> {
        let tienda = &ctx.accounts.tienda;
        msg!("--- TIENDA DE JERSEYS CRUZ AZUL: {} ---", tienda.nombre);
        
        for jersey in tienda.inventario.iter() {
            msg!("Jersey: {} | Talla: {} | Precio: {} | Stock: {}", 
                jersey.modelo, jersey.talla, jersey.precio, jersey.stock);
        }
        Ok(())
    }
}

// --- ESTRUCTURAS DE DATOS ---

#[account]
#[derive(InitSpace)]
pub struct TiendaJerseysCruzAzul {
    #[max_len(50)]
    pub nombre: String,
    pub owner: Pubkey,
    #[max_len(20)] // Límite de 20 jerseys en el inventario para no exceder los 10KB de una PDA simple
    pub inventario: Vec<Jersey>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct Jersey {
    #[max_len(50)]
    pub modelo: String,
    #[max_len(5)] // XS, S, M, L, XL, XXL, etc.
    pub talla: String,
    pub precio: u64,
    pub stock: u32,
}

// --- CONTEXTOS DE INSTRUCCIONES ---

#[derive(Accounts)]
pub struct CrearTienda<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + TiendaJerseysCruzAzul::INIT_SPACE,
        seeds = [b"tienda_jerseys_ca", owner.key().as_ref()],
        bump
    )]
    pub tienda: Account<'info, TiendaJerseysCruzAzul>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GestionTienda<'info> {
    #[account(mut, has_one = owner)]
    pub tienda: Account<'info, TiendaJerseysCruzAzul>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct VerTienda<'info> {
    pub tienda: Account<'info, TiendaJerseysCruzAzul>,
}

// --- ERRORES ---

#[error_code]
pub enum ErrorCode {
    #[msg("El jersey no existe en la tienda.")]
    JerseyNoEncontrado,
    #[msg("La tienda ya no tiene espacio para más jerseys.")]
    TiendaLlena,
}