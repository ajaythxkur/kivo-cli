use crate::collections::invocation::CollectionInvocation;

pub fn interpolate(value: &str, invocation: &CollectionInvocation) -> anyhow::Result<String> {
    let mut result = value.to_string();

    for (key, value) in &invocation.params {
        let placeholder = format!("{{{key}}}");

        result = result.replace(&placeholder, value);
    }

    Ok(result)
}
