CREATE TYPE pau AS ENUM (
    'P1',
    'P2',
    'P3',
    'P4',
    'P5',
    'TE'
);

CREATE TYPE tcp AS ENUM (
    'AC',
    'AP',
    'BA',
    'BC',
    'CA',
    'CC',
    'GP',
    'LJ',
    'LV',
    'SL',
    'VC',
    'VR',
    'VV'
);

CREATE TYPE dtou AS ENUM (
    'territorial',
    'residencial',
    'nao_residencial'
);

CREATE TABLE itbis (
    id INT  primary key GENERATED ALWAYS AS IDENTITY,
    endereco TEXT NOT NULL CHECK (endereco != ''),
    bairro TEXT NOT NULL CHECK (bairro != ''),
    ano_de_construcao_unidade INTEGER NOT NULL CHECK (ano_de_construcao_unidade BETWEEN 1800 AND 2100),
    area_terreno_total DECIMAL NOT NULL CHECK (area_terreno_total > 0),
    area_construida_adquirida DECIMAL CHECK (area_construida_adquirida > 0),
    area_adquirida_unidades_somadas DECIMAL CHECK (area_adquirida_unidades_somadas > area_construida_adquirida),
    padrao_acabamento_unidade pau,
    fracao_ideal_adquirida DECIMAL CHECK (fracao_ideal_adquirida > 0),
    tipo_construtivo_preponderante tcp,
    descricao_tipo_ocupacao_unidade dtou,
    valor_declarado DECIMAL NOT NULL CHECK (valor_declarado > 0),
    valor_base_calculo DECIMAL NOT NULL CHECK (valor_base_calculo > 0),
    zona_uso TEXT NOT NULL CHECK (zona_uso != ''),
    data_quitacao DATE NOT NULL
);
