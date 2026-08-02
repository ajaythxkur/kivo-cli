#[derive(Debug)]
pub struct CollectionInvocation {
    pub collection: String,
    pub command: String,
    pub params: Vec<(String, String)>,
}

impl CollectionInvocation {
    pub fn from_args(args: &[String]) -> anyhow::Result<Self> {
        if args.len() < 2 {
            anyhow::bail!("Expected <collection> <command>")
        }

        Ok(Self {
            collection: args[0].clone(),
            command: args[1].clone(),
            params: Self::parse_params(&args[2..])?,
        })
    }

    fn parse_params(args: &[String]) -> anyhow::Result<Vec<(String, String)>> {
        let mut params = Vec::new();

        let mut iter = args.iter();
        while let Some(key) = iter.next() {
            if !key.starts_with("--") {
                anyhow::bail!("Expected parameter starting with '--' found '{}'", key);
            }

            let value = iter
                .next()
                .ok_or_else(|| anyhow::anyhow!("Missing value for '{}'", key))?;

            let key = key.trim_start_matches("--").to_string();

            params.push((key, value.clone()));
        }

        Ok(params)
    }
}
