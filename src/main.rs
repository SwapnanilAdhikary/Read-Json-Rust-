use serde::{Deserialize,Serialize};
#[derive(Serialize,Deserialize,Debug)]
struct Paragraph{
    name: String,
}
#[derive(Serialize,Deserialize,Debug)]
struct Article{
    article: String,
    author: String,
    paragraphs: Vec<Paragraph>,
}

fn main(){
    let json = r#"
    {
    "article":"how to work with json in rust",
    "author":"Swapnanil Adhikary",
    "paragraphs":[
        {
            "name":"paragraph 1"
        },
        {
            "name":"paragraph 2"
        }
    ]
    }"#;
    let parsed: Article = read_json(json);
    println!("Parsed: {:?}",parsed.paragraphs[0].name);
}

fn read_json(json: &str) -> Article{
    let parsed: Article = serde_json::from_str(json).unwrap();
    return parsed
}
