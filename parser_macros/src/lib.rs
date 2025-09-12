use quote::quote;
use unsynn::*;

unsynn! {
    struct FuncDef {
        func: Ident,
        name: Ident,
        generics: Optional<BracketGroupContaining<CommaDelimitedVec<Ident>>>,
        params: ParenthesisGroup,
        arrow: Arrow,
        out_ty: Type
    }
}
unsynn! {
    struct Type {
        ty: Repeats<1, 10, Cons<Except<BraceGroup>, TokenTree>>
    }
}
keyword! {
    Pub = "pub";
}

operator! {
    Arrow = "->";
}

#[proc_macro_attribute]
pub fn parser(
    arg_stream: proc_macro::TokenStream,
    token_stream: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let token_stream = TokenStream::from(token_stream);

    let token_stream = parser_impl(TokenStream::from(arg_stream), token_stream).unwrap();

    token_stream.into()
}

fn parser_impl(_arg_stream: TokenStream, token_stream: TokenStream) -> Result<TokenStream> {
    let mut iter = token_stream.to_token_iter();
    let kw_pub = Pub::parse(&mut iter)
        .map(|kw_pub| kw_pub.to_token_stream())
        .unwrap_or_default();
    let parsed = FuncDef::parse(&mut iter)?;
    let name = parsed.name;
    let params = parsed.params.into_token_stream();
    let out_ty = parsed.out_ty.ty.into_token_stream();
    let rest = iter.to_token_stream();
    let generics = parsed.generics.0.to_token_stream();

    let output = quote! {
        #kw_pub fn #name<'src, I, #generics>#params -> impl EepyParser<'src, I, AST<#out_ty>> where I: EepyInput<'src>, #rest
    };

    Ok(output)
}
