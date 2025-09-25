use arm::merkle_path::Hashable;
use risc0_zkvm::guest::env;
use risc0_zkvm::sha::Digest;

fn main() {
    let (path, leaf): (Vec<(Digest, bool, bool)>, Digest) = env::read();

    let root = path
        .iter()
        .fold(leaf, |root, (p, leaf_is_on_right, is_dummy_leaf)| {
            let p_digest: Digest = Digest::from(p.clone());
            if !is_dummy_leaf {
                return root;
            }
            match leaf_is_on_right {
                false => Digest::combine(&root, &p_digest),
                true => Digest::combine(&p_digest, &root),
            }
        });

    env::commit(&(root, path.clone(), path.len() as u32));
}
