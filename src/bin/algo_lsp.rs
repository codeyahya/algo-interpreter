use lsp_server::Connection;

fn main() {
    let (connection, io_threads) = Connection::stdio();
    if let Err(error) = algo::lsp::run(connection) {
        eprintln!("algo-lsp: {error}");
        std::process::exit(1);
    }
    if let Err(error) = io_threads.join() {
        eprintln!("algo-lsp: transport thread failed: {error}");
        std::process::exit(1);
    }
}
