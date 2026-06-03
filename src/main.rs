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

    write::write(connstr, &rows)?;

    Ok(())
}
