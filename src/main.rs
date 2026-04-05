use rart::AdaptiveRadixTree;
// use rart::ArrayKey;
use rart::VectorKey;
// fn main() {
//     let mut tree = AdaptiveRadixTree::<VectorKey, u8>::new();
//     tree.insert("hello", 1);
//     tree.insert("hi", 2);
//     tree.insert("hey", 3);

//     println!("{:?}", tree.get("hello"));
//     println!("{:?}", tree.get("hi"));
//     println!("{:?}", tree.get("hey"));
// }

fn main() {
    let mut tree = AdaptiveRadixTree::<VectorKey, _>::new();
    tree.insert("helloooo", 1);
    tree.insert("hellooooo", 2);
    tree.insert("helloooooo", 3);

    println!("{:?}", tree.get("helloooo"));
    println!("{:?}", tree.get("hellooooo"));
    println!("{:?}", tree.get("helloooooo"));
    println!("{:?}", tree.get("hellooo"));
}

