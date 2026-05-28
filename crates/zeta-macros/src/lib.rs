extern crate proc_macro;

mod codegen;

use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn zeta(attr_ts: TokenStream, item: TokenStream) -> TokenStream {
    expand_zeta(attr_ts, item)
}

fn expand_zeta(_attr_ts: TokenStream, item: TokenStream) -> TokenStream {
    let fn_item = syn::parse_macro_input!(item as syn::ItemFn);
    let fn_name = &fn_item.sig.ident;
    let kernel = match zeta_ir::Kernel::from_syn_item_fn(&fn_item) {
        Ok(kernel) => kernel,
        Err(err) => return err.to_compile_error().into(),
    };

    eprintln!("{:#?}", kernel);

    let expanded = codegen::kernel_wrapper(fn_name, &kernel);

    expanded.into()
}
