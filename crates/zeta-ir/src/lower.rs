use syn::{FnArg, ItemFn, Pat, ReturnType, Type, spanned::Spanned};

use crate::{Kernel, Param, Ty};

impl Kernel {
    pub fn from_syn_item_fn(item: &ItemFn) -> syn::Result<Self> {
        let params = item
            .sig
            .inputs
            .iter()
            .map(lower_param)
            .collect::<syn::Result<Vec<_>>>()?;

        Ok(Self {
            name: item.sig.ident.to_string(),
            params,
            return_ty: lower_return_type(&item.sig.output)?,
        })
    }
}

fn lower_param(arg: &FnArg) -> syn::Result<Param> {
    match arg {
        FnArg::Receiver(receiver) => Err(syn::Error::new(
            receiver.span(),
            "zeta kernels do not support self parameters",
        )),
        FnArg::Typed(pat_ty) => {
            let Pat::Ident(pat_ident) = pat_ty.pat.as_ref() else {
                return Err(syn::Error::new(
                    pat_ty.pat.span(),
                    "zeta kernel parameters must be simple identifiers",
                ));
            };

            Ok(Param {
                name: pat_ident.ident.to_string(),
                ty: lower_type(&pat_ty.ty)?,
            })
        }
    }
}

fn lower_return_type(return_type: &ReturnType) -> syn::Result<Ty> {
    match return_type {
        ReturnType::Default => Ok(Ty::Unit),
        ReturnType::Type(_, ty) => lower_type(ty),
    }
}

fn lower_type(ty: &Type) -> syn::Result<Ty> {
    let Type::Path(type_path) = ty else {
        return Err(syn::Error::new(
            ty.span(),
            "zeta only supports primitive scalar types for now",
        ));
    };

    if type_path.qself.is_some() || type_path.path.segments.len() != 1 {
        return Err(syn::Error::new(
            type_path.span(),
            "zeta only supports unqualified primitive scalar types for now",
        ));
    }

    let ident = &type_path.path.segments[0].ident;
    match ident.to_string().as_str() {
        "f32" => Ok(Ty::F32),
        "f64" => Ok(Ty::F64),
        "i32" => Ok(Ty::I32),
        "i64" => Ok(Ty::I64),
        "u32" => Ok(Ty::U32),
        "u64" => Ok(Ty::U64),
        "bool" => Ok(Ty::Bool),
        _ => Err(syn::Error::new(
            ident.span(),
            "unsupported zeta kernel type",
        )),
    }
}
