mod enums;
mod read;
mod schema;
mod write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const DB_URL: &str = "DATABASE_URL=";
    let env = std::fs::read_to_string(".env")?;

    let connstr = env.lines().find_map(|l| l.strip_prefix(DB_URL)).unwrap();

    let rows = read::read("relatorios.tar.xz")?;
    dbg!(rows.len());

    // let mut anos: HashMap<_, u64> = HashMap::new();

    // for row in rows {
    //     *anos.entry(row.ano_de_construcao_unidade).or_default() += 1;
    // }

    // let mut anos = anos.into_iter().collect::<Vec<_>>();
    // anos.sort_by_key(|(ano, _)| *ano);

    // for (a, b) in anos {
    //     println!("ano {a} count {b}");
    // }

    write::write(connstr, &rows)?;

    Ok(())
}
