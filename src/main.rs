use wasmtime::{Engine, Instance, Module, Store};

fn main() {
    let engine = Engine::default();

    // let mut s = String::new();
    // std::io::stdin().read_line(&mut s).unwrap();
    // let input_code = s.trim().to_string();

    let input_code = "i32.const 1\ni32.const 2\ni32.add";

    let wat = format!(
        r#"
(module
  (func (export "main") (result i32)
    {}
  )
)
"#,
        input_code
    );

    let wasm = wat::parse_str(wat).unwrap();
    let module = Module::new(&engine, wasm).unwrap();
    let mut store = Store::new(&engine, ());

    let instance = Instance::new(&mut store, &module, &[]).unwrap();

    let add = instance
        .get_typed_func::<(i32, i32), i32>(&mut store, "add")
        .unwrap();

    let res = add.call(&mut store, (1, 2)).unwrap();

    println!("{}", res);
}
