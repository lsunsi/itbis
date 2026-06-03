// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "dtou"))]
    pub struct Dtou;

    #[derive(diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "pau"))]
    pub struct Pau;

    #[derive(diesel::query_builder::QueryId, diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "tcp"))]
    pub struct Tcp;
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::Pau;
    use super::sql_types::Tcp;
    use super::sql_types::Dtou;

    itbis (id) {
        id -> Int4,
        endereco -> Text,
        bairro -> Text,
        ano_de_construcao_unidade -> Nullable<Int4>,
        area_terreno_total -> Numeric,
        area_construida_adquirida -> Nullable<Numeric>,
        area_adquirida_unidades_somadas -> Nullable<Numeric>,
        padrao_acabamento_unidade -> Nullable<Pau>,
        fracao_ideal_adquirida -> Nullable<Numeric>,
        tipo_construtivo_preponderante -> Nullable<Tcp>,
        descricao_tipo_ocupacao_unidade -> Nullable<Dtou>,
        valor_declarado -> Nullable<Numeric>,
        valor_base_calculo -> Numeric,
        zona_uso -> Text,
        data_quitacao -> Date,
    }
}
