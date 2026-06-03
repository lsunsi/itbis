pub fn read(path: &str) -> Result<Vec<Row>, std::io::Error> {
    let tar_gz = std::fs::File::open(path)?;
    let tar = xz::read::XzDecoder::new(tar_gz);
    let mut archive = tar::Archive::new(tar);

    let mut rows = Vec::new();

    for entry in archive.entries()? {
        let entry = entry?;

        let mut rdr = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .delimiter(b';')
            .from_reader(entry);

        for row in rdr.deserialize::<Row>() {
            rows.push(row?);
        }
    }

    Ok(rows)
}

#[derive(Clone, Copy, strum::EnumString)]
pub enum Pau {
    P1,
    P2,
    P3,
    P4,
    P5,
    TE,
}

#[derive(Clone, Copy, strum::EnumString)]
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

#[derive(Clone, Copy, strum::EnumString)]
pub enum Dtou {
    #[strum(serialize = "TERRITORIAL")]
    Territorial,
    #[strum(serialize = "RESIDENCIAL")]
    Residencial,
    #[strum(serialize = "NAO RESIDENCIAL")]
    NaoResidencial,
}

#[derive(serde::Deserialize)]
pub struct Row {
    #[serde(rename = "Endereco", alias = "Endereco Completo")]
    pub endereco: String,
    #[serde(rename = "Bairro")]
    pub bairro: String,
    #[serde(
        rename = "Ano de Construcao Unidade",
        alias = "Ano de Construcao (Unidade)",
        deserialize_with = "deser::ano_opt"
    )]
    pub ano_de_construcao_unidade: Option<i32>,
    #[serde(rename = "Area Terreno Total", deserialize_with = "deser::decimal")]
    pub area_terreno_total: rust_decimal::Decimal,
    #[serde(
        rename = "Area Construida Adquirida",
        deserialize_with = "deser::decimal_opt"
    )]
    pub area_construida_adquirida: Option<rust_decimal::Decimal>,
    #[serde(
        rename = "Area Adquirida Unidades Somadas",
        alias = "Area Adquirida (Unidades Somadas)",
        deserialize_with = "deser::decimal_opt"
    )]
    pub area_adquirida_unidades_somadas: Option<rust_decimal::Decimal>,
    #[serde(
        rename = "Padrao Acabamento Unidade",
        alias = "Padrao Acabamento (Unidade)",
        deserialize_with = "deser::pau_opt"
    )]
    pub padrao_acabamento_unidade: Option<Pau>,
    #[serde(rename = "Fracao Ideal Adquirida", deserialize_with = "deser::decimal")]
    pub fracao_ideal_adquirida: rust_decimal::Decimal,
    #[serde(
        rename = "Tipo Construtivo Preponderante",
        deserialize_with = "deser::tcp_opt"
    )]
    pub tipo_construtivo_preponderante: Option<Tcp>,
    #[serde(
        rename = "Descricao Tipo Ocupacao Unidade",
        alias = "Descrição Tipo Ocupacao Unidade",
        alias = "Descrição Tipo Ocupacao (Unidade)",
        deserialize_with = "deser::dtou_opt",
        default
    )]
    pub descricao_tipo_ocupacao_unidade: Option<Dtou>,
    #[serde(rename = "Valor Declarado", deserialize_with = "deser::decimal_opt")]
    pub valor_declarado: Option<rust_decimal::Decimal>,
    #[serde(rename = "Valor Base Calculo", deserialize_with = "deser::decimal")]
    pub valor_base_calculo: rust_decimal::Decimal,
    #[serde(rename = "Zona Uso", alias = "Zona Uso ITBI")]
    pub zona_uso: String,
    #[serde(
        rename = "Data Quitacao",
        alias = "Data Quitacao Transacao",
        deserialize_with = "deser::date"
    )]
    pub data_quitacao: time::Date,
}

mod deser {
    use serde::de::{Deserialize, Deserializer, Error};

    pub fn decimal<'d, D: Deserializer<'d>>(d: D) -> Result<rust_decimal::Decimal, D::Error> {
        Deserialize::deserialize(d).and_then(parse_decimal)
    }

    pub fn decimal_opt<'d, D: Deserializer<'d>>(
        d: D,
    ) -> Result<Option<rust_decimal::Decimal>, D::Error> {
        Deserialize::deserialize(d).and_then(|s: &str| {
            (s != "-" && s != "0")
                .then_some(parse_decimal(s))
                .transpose()
        })
    }

    pub fn ano_opt<'d, D: Deserializer<'d>>(d: D) -> Result<Option<i32>, D::Error> {
        Deserialize::deserialize(d).and_then(|s: i32| Ok(matches!(s, 1900..=2100).then_some(s)))
    }

    pub fn tcp_opt<'d, D: Deserializer<'d>>(d: D) -> Result<Option<super::Tcp>, D::Error> {
        Deserialize::deserialize(d).and_then(|s: &str| {
            (s != "-3")
                .then_some(s.parse().map_err(Error::custom))
                .transpose()
        })
    }

    pub fn pau_opt<'d, D: Deserializer<'d>>(d: D) -> Result<Option<super::Pau>, D::Error> {
        Deserialize::deserialize(d).and_then(|s: &str| {
            (s != "VALOR NULO")
                .then_some(s.parse().map_err(Error::custom))
                .transpose()
        })
    }

    pub fn dtou_opt<'d, D: Deserializer<'d>>(d: D) -> Result<Option<super::Dtou>, D::Error> {
        Deserialize::deserialize(d).and_then(|s: &str| {
            (s != "VALOR NULO")
                .then_some(s.parse().map_err(Error::custom))
                .transpose()
        })
    }

    pub fn date<'d, D: Deserializer<'d>>(d: D) -> Result<time::Date, D::Error> {
        let format = time::macros::format_description!("[day]/[month]/[year]");
        Deserialize::deserialize(d)
            .and_then(|s: &str| time::Date::parse(s, &format).map_err(Error::custom))
    }

    fn parse_decimal<E: Error>(s: &str) -> Result<rust_decimal::Decimal, E> {
        let s = s.replace('.', "").replace(",", ".");
        s.parse().map_err(Error::custom)
    }
}
