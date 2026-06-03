#[derive(Debug, diesel_derive_enum::DbEnum)]
#[ExistingTypePath = "crate::schema::sql_types::Pau"]
#[DbValueStyle = "verbatim"]
pub enum Pau {
    P1,
    P2,
    P3,
    P4,
    P5,
    TE,
}

impl From<crate::read::Pau> for Pau {
    fn from(value: crate::read::Pau) -> Self {
        match value {
            crate::read::Pau::P1 => Self::P1,
            crate::read::Pau::P2 => Self::P2,
            crate::read::Pau::P3 => Self::P3,
            crate::read::Pau::P4 => Self::P4,
            crate::read::Pau::P5 => Self::P5,
            crate::read::Pau::TE => Self::TE,
        }
    }
}

#[derive(Debug, diesel_derive_enum::DbEnum)]
#[ExistingTypePath = "crate::schema::sql_types::Tcp"]
#[DbValueStyle = "verbatim"]
pub enum Tcp {
    AC, // Apartamento comercial
    AP, // Apartamento
    BA, // Barracão
    BC, // Barracão comercial
    CA, // Casa
    CC, // Casa comercial
    GP, // Galpão
    LJ, // Loja
    LV, // Lote vago
    SL, // Sala
    VC, // Vaga de garagem comercial
    VR, // Vaga de garagem residencial
    VV, // Vaga de garagem uso misto,
}

impl From<crate::read::Tcp> for Tcp {
    fn from(value: crate::read::Tcp) -> Self {
        match value {
            crate::read::Tcp::AC => Self::AC,
            crate::read::Tcp::AP => Self::AP,
            crate::read::Tcp::BA => Self::BA,
            crate::read::Tcp::BC => Self::BC,
            crate::read::Tcp::CA => Self::CA,
            crate::read::Tcp::CC => Self::CC,
            crate::read::Tcp::GP => Self::GP,
            crate::read::Tcp::LJ => Self::LJ,
            crate::read::Tcp::LV => Self::LV,
            crate::read::Tcp::SL => Self::SL,
            crate::read::Tcp::VC => Self::VC,
            crate::read::Tcp::VR => Self::VR,
            crate::read::Tcp::VV => Self::VV,
        }
    }
}

#[derive(Debug, diesel_derive_enum::DbEnum)]
#[ExistingTypePath = "crate::schema::sql_types::Dtou"]
pub enum Dtou {
    Territorial,
    Residencial,
    NaoResidencial,
}

impl From<crate::read::Dtou> for Dtou {
    fn from(value: crate::read::Dtou) -> Self {
        match value {
            crate::read::Dtou::Territorial => Self::Territorial,
            crate::read::Dtou::Residencial => Self::Residencial,
            crate::read::Dtou::NaoResidencial => Self::NaoResidencial,
        }
    }
}
