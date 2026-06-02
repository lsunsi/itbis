fn main() -> Result<(), std::io::Error> {
    let tar_gz = std::fs::File::open("relatorios.tar.xz")?;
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

    dbg!(rows.len());

    dbg!(
        rows.into_iter()
            .filter(|row| row.descricao_tipo_ocupacao_unidade.is_none())
            .count()
    );

    Ok(())
}

#[derive(serde::Deserialize)]
struct Row {
    #[serde(rename = "Endereco", alias = "Endereco Completo")]
    endereco: String,
    #[serde(rename = "Bairro")]
    bairro: String,
    #[serde(
        rename = "Ano de Construcao Unidade",
        alias = "Ano de Construcao (Unidade)"
    )]
    ano_de_construcao_unidade: String,
    #[serde(rename = "Area Terreno Total")]
    area_terreno_total: String,
    #[serde(rename = "Area Construida Adquirida")]
    area_construida_adquirida: String,
    #[serde(
        rename = "Area Adquirida Unidades Somadas",
        alias = "Area Adquirida (Unidades Somadas)"
    )]
    area_adquirida_unidades_somadas: String,
    #[serde(
        rename = "Padrao Acabamento Unidade",
        alias = "Padrao Acabamento (Unidade)"
    )]
    padrao_acabamento_unidade: String,
    #[serde(rename = "Fracao Ideal Adquirida")]
    fracao_ideal_adquirida: String,
    #[serde(rename = "Tipo Construtivo Preponderante")]
    tipo_construtivo_preponderante: String,
    #[serde(
        rename = "Descricao Tipo Ocupacao Unidade",
        alias = "Descrição Tipo Ocupacao Unidade",
        alias = "Descrição Tipo Ocupacao (Unidade)"
    )]
    descricao_tipo_ocupacao_unidade: Option<String>,
    #[serde(rename = "Valor Declarado")]
    valor_declarado: String,
    #[serde(rename = "Valor Base Calculo")]
    valor_base_calculo: String,
    #[serde(rename = "Zona Uso", alias = "Zona Uso ITBI")]
    zona_uso: String,
    #[serde(rename = "Data Quitacao", alias = "Data Quitacao Transacao")]
    data_quitacao: String,
}
