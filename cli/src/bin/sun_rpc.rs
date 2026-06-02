// Copyright 2023 Remi Bernotavicius

use clap::Parser;
use std::net::TcpStream;
use sun_rpc::{AuthSysParameters, Gid, Uid};
use sun_rpc_client::Result;

#[derive(Parser)]
struct Options {
    host: String,
    #[clap(default_value_t = sun_rpc_client::PORT_MAPPER_PORT)]
    port: u16,
}

fn main() -> Result<()> {
    let opts = Options::parse();

    let transport = TcpStream::connect((opts.host, opts.port))?;
    let credentials = AuthSysParameters {
        stamp: 0,
        machine_name: "test-machine".into(),
        uid: Uid(0),
        gid: Gid(0),
        gids: vec![Gid(0)],
    }
    .into();
    let mut client =
        sun_rpc_client::RpcClient::new(transport, sun_rpc_client::PORT_MAPPER, credentials);
    client.send_request(sun_rpc_client::NULL_PROCEDURE, ())?;
    client.receive_reply::<()>()?;

    Ok(())
}
