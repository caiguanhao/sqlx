use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

pub fn expand_derive_jsonb(input: &DeriveInput) -> syn::Result<TokenStream> {
    let ident = &input.ident;
    let (_, ty_generics, where_clause) = input.generics.split_for_impl();

    let mut tts = TokenStream::new();

    if cfg!(feature = "postgres") {
        tts.extend(quote!(
            #[automatically_derived]
            impl ::sqlx::Type<::sqlx::postgres::Postgres> for #ident #ty_generics #where_clause {
                fn type_info() -> ::sqlx::postgres::PgTypeInfo {
                    ::sqlx::postgres::PgTypeInfo::with_name("jsonb")
                }
            }

            #[automatically_derived]
            impl ::sqlx::encode::Encode<'_, ::sqlx::postgres::Postgres> for #ident #ty_generics #where_clause {
                fn encode_by_ref(
                    &self,
                    buf: &mut ::sqlx::postgres::PgArgumentBuffer,
                ) -> ::std::result::Result<::sqlx::encode::IsNull, ::sqlx::error::BoxDynError> {
                    ::sqlx::types::Json(self).encode_by_ref(buf)
                }
            }

            #[automatically_derived]
            impl<'r> ::sqlx::decode::Decode<'r, ::sqlx::postgres::Postgres> for #ident #ty_generics #where_clause {
                fn decode(
                    value: ::sqlx::postgres::PgValueRef<'r>
                ) -> ::std::result::Result<Self, ::sqlx::error::BoxDynError> {
                    Ok(<::sqlx::types::Json<Self> as ::sqlx::decode::Decode<::sqlx::postgres::Postgres>>::decode(value)?.0)
                }
            }
        ));
    }

    Ok(tts)
}
