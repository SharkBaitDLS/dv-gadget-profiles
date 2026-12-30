use interoptopus::Interop;
use interoptopus::util::NamespaceMappings;
use interoptopus_backend_csharp::overloads::DotNet;
use interoptopus_backend_csharp::{Config, Generator};

use std::{fs, path::Path};

const MODULE: &str = "GadgetProfiles.RustLib";
const BINDINGS: &str = "../../bindings";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(BINDINGS);
    fs::create_dir_all(path)?;

    let config = Config {
        dll_name: "gadget_profiles_rust".to_string(),
        namespace_mappings: NamespaceMappings::new(MODULE),
        ..Config::default()
    };

    Generator::new(config, dv_gadget_profiles_lib::ffi_inventory())
        .add_overload_writer(DotNet::new())
        .write_file(path.join("Interop.cs"))?;

    Ok(())
}
