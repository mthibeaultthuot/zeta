use proc_macro2::{Ident, TokenStream};
use quote::quote;
use zeta_ir::{Kernel, Param, Ty};

pub fn kernel_wrapper(fn_name: &Ident, kernel: &Kernel) -> TokenStream {
    let name = &kernel.name;
    let params = kernel.params.iter().map(param_tokens);
    let return_ty = ty_tokens(&kernel.return_ty);

    quote! {
        #[allow(non_camel_case_types)]
        pub struct #fn_name;

        impl #fn_name {
            pub fn kernel() -> ::zeta_ir::Kernel {
                ::zeta_ir::Kernel {
                    name: #name.to_string(),
                    params: vec![#(#params),*],
                    return_ty: #return_ty,
                }
            }

            pub fn source() -> &'static str {
                stringify!(#fn_name)
            }
        }
    }
}

fn param_tokens(param: &Param) -> TokenStream {
    let name = &param.name;
    let ty = ty_tokens(&param.ty);

    quote! {
        ::zeta_ir::Param {
            name: #name.to_string(),
            ty: #ty,
        }
    }
}

fn ty_tokens(ty: &Ty) -> TokenStream {
    match ty {
        Ty::Unit => quote!(::zeta_ir::Ty::Unit),
        Ty::F32 => quote!(::zeta_ir::Ty::F32),
        Ty::F64 => quote!(::zeta_ir::Ty::F64),
        Ty::I32 => quote!(::zeta_ir::Ty::I32),
        Ty::I64 => quote!(::zeta_ir::Ty::I64),
        Ty::U32 => quote!(::zeta_ir::Ty::U32),
        Ty::U64 => quote!(::zeta_ir::Ty::U64),
        Ty::Bool => quote!(::zeta_ir::Ty::Bool),
    }
}
