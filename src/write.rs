pub fn write(connstr: &str, rows: &[crate::read::Row]) -> Result<(), Box<dyn std::error::Error>> {
    use crate::{
        enums::{Dtou, Pau, Tcp},
        schema::itbis,
    };
    use diesel::{Connection, ExpressionMethods, RunQueryDsl};

    let mut conn = diesel::PgConnection::establish(connstr)?;

    let rows = rows
        .into_iter()
        .map(|row| {
            (
                itbis::endereco.eq(&row.endereco),
                itbis::bairro.eq(&row.bairro),
                itbis::ano_de_construcao_unidade.eq(row.ano_de_construcao_unidade),
                itbis::area_terreno_total.eq(row.area_terreno_total),
                itbis::area_construida_adquirida.eq(row.area_construida_adquirida),
                itbis::area_adquirida_unidades_somadas.eq(row.area_adquirida_unidades_somadas),
                itbis::padrao_acabamento_unidade.eq(row.padrao_acabamento_unidade.map(Pau::from)),
                itbis::fracao_ideal_adquirida.eq(row.fracao_ideal_adquirida),
                itbis::tipo_construtivo_preponderante
                    .eq(row.tipo_construtivo_preponderante.map(Tcp::from)),
                itbis::descricao_tipo_ocupacao_unidade
                    .eq(row.descricao_tipo_ocupacao_unidade.map(Dtou::from)),
                itbis::valor_declarado.eq(row.valor_declarado),
                itbis::valor_base_calculo.eq(row.valor_base_calculo),
                itbis::zona_uso.eq(&row.zona_uso),
                itbis::data_quitacao.eq(row.data_quitacao),
            )
        })
        .collect::<Vec<_>>();

    conn.transaction(|conn| {
        for rows in rows.chunks(1024) {
            diesel::insert_into(itbis::table)
                .values(rows)
                .execute(conn)?;
        }

        Ok(())
    })
}
