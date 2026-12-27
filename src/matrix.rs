//! Matrix expansion for authorization batches.

use std::{collections::HashSet, str::Chars};

use anyhow::{Context, Result, anyhow, bail, ensure};
use treetop_client::RequestLimits;

/// One matrix permutation, in request order.
#[derive(Debug, Clone)]
pub struct MatrixQuery {
    pub principal: String,
    pub action: String,
    pub resource_type: String,
    pub resource_id: String,
    pub attrs: Vec<(String, String)>,
    pub query_id: String,
}

pub(crate) struct ExpandedMatrix {
    pub queries: Vec<MatrixQuery>,
    pub dimensions: [usize; 5],
}

fn too_large() -> anyhow::Error {
    anyhow!(
        "matrix exceeds the {}-request limit. Split it into smaller checks",
        RequestLimits::default().max_batch_size
    )
}

/// Parse a bracket group before multiplying it into the current segment.
fn expand_group(chars: &mut Chars<'_>, prefixes: &mut Vec<String>, budget: usize) -> Result<()> {
    let mut options = Vec::new();
    let mut value = String::new();
    loop {
        match chars.next().context("unmatched '[' in matrix")? {
            '\\' => value.push(chars.next().context("incomplete matrix escape")?),
            '[' => bail!("nested '[' in matrix"),
            delimiter @ ('|' | ']') => {
                ensure!(
                    !value.trim().is_empty(),
                    "empty alternative in matrix group"
                );
                if options.len() >= budget / prefixes.len() {
                    return Err(too_large());
                }
                options.push(format!("[{}]", value.trim()));
                if delimiter == ']' {
                    break;
                }
                value.clear();
            }
            ch => value.push(ch),
        }
    }

    if let [single] = &options[..] {
        for prefix in prefixes {
            prefix.push_str(single);
        }
    } else {
        let mut expanded = Vec::with_capacity(prefixes.len() * options.len());
        for prefix in prefixes.iter() {
            for option in &options {
                expanded.push(format!("{prefix}{option}"));
            }
        }
        *prefixes = expanded;
    }
    Ok(())
}

/// Keep escaped delimiters literal. Only unescaped top-level pipes start
/// a new segment. Each successful parse has between one and budget values.
fn parse_alternatives(input: &str, budget: usize) -> Result<Vec<String>> {
    if !input.contains(['|', '[', ']', '\\']) {
        return Ok(vec![input.to_owned()]);
    }

    let mut values = Vec::new();
    let mut segment = vec![String::new()];
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '[' => expand_group(&mut chars, &mut segment, budget - values.len())?,
            ']' => bail!("unmatched ']' in matrix"),
            '|' => {
                ensure!(
                    !segment[0].is_empty() && !chars.as_str().is_empty(),
                    "empty alternative in matrix"
                );
                values.append(&mut segment);
                if values.len() >= budget {
                    return Err(too_large());
                }
                segment.push(String::new());
            }
            _ => {
                let literal = if ch == '\\' {
                    chars.next().context("incomplete matrix escape")?
                } else {
                    ch
                };
                for value in &mut segment {
                    value.push(literal);
                }
            }
        }
    }
    values.extend(segment);
    Ok(values)
}

/// Variation is a property of each input axis. Compute it once before
/// generating rows instead of searching every row for every attribute.
struct Axis {
    values: Vec<String>,
    varies: bool,
}

impl Axis {
    fn parse(input: &str, count: &mut usize) -> Result<Self> {
        let budget = RequestLimits::default().max_batch_size / *count;
        let values = parse_alternatives(input, budget)?;
        // The parser enforced the remaining budget before allocating.
        *count *= values.len();
        let varies = values.windows(2).any(|pair| pair[0] != pair[1]);
        Ok(Self { values, varies })
    }

    // Consume one digit of the row number, starting with the fastest axis.
    fn select(&self, row: &mut usize) -> &str {
        let len = self.values.len();
        let value = &self.values[*row % len];
        *row /= len;
        value
    }

    fn append_id(&self, id: &mut String, key: Option<&str>, value: &str) {
        if !self.varies {
            return;
        }
        if !id.is_empty() {
            id.push('|');
        }
        if let Some(key) = key {
            id.push_str(key);
            id.push('=');
        }
        // Retain namespaces, and distinguish literal pipes from field separators.
        for ch in value.chars() {
            if matches!(ch, '|' | '\\') {
                id.push('\\');
            }
            id.push(ch);
        }
    }
}

/// Expand a check into one batch, bounded by the SDK default batch size.
///
/// # Errors
///
/// Returns an error for malformed alternatives, duplicate attribute keys,
/// or a matrix larger than one default authorization batch.
pub fn expand_matrix(
    principal: &str,
    action: &str,
    resource_type: &str,
    resource_id: &str,
    attrs: Vec<(String, String)>,
) -> Result<Vec<MatrixQuery>> {
    Ok(prepare_matrix(principal, action, resource_type, resource_id, attrs)?.queries)
}

pub(crate) fn prepare_matrix(
    principal: &str,
    action: &str,
    resource_type: &str,
    resource_id: &str,
    attrs: Vec<(String, String)>,
) -> Result<ExpandedMatrix> {
    // The CLI parses principal group lists after matrix expansion. Never
    // reinterpret an escaped literal bracket as a membership declaration.
    if principal.contains('\\') {
        let mut chars = principal.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                ensure!(
                    !matches!(chars.next(), Some('[' | ']')),
                    "principal brackets are reserved for a group list"
                );
            }
        }
    }

    let mut total = 1;
    let principals = Axis::parse(principal, &mut total)?;
    let actions = Axis::parse(action, &mut total)?;
    let types = Axis::parse(resource_type, &mut total)?;
    let ids = Axis::parse(resource_id, &mut total)?;
    let base_count = total;

    let mut attributes = Vec::with_capacity(attrs.len());
    let mut keys = HashSet::with_capacity(attrs.len());
    for (key, value) in &attrs {
        ensure!(keys.insert(key), "duplicate matrix resource attribute");
        attributes.push((key.as_str(), Axis::parse(value, &mut total)?));
    }

    let attr_count = total / base_count;
    let dimensions = [
        principals.values.len(),
        actions.values.len(),
        types.values.len(),
        ids.values.len(),
        attr_count,
    ];
    let mut queries = Vec::with_capacity(total);
    for index in 0..total {
        // Preserve action-major order. Attributes change fastest, in
        // declaration order, without cloning intermediate permutations.
        let mut row = index / attr_count;
        let resource_id = ids.select(&mut row);
        let resource_type = types.select(&mut row);
        let principal = principals.select(&mut row);
        let action = actions.select(&mut row);

        let mut query_id = String::new();
        principals.append_id(&mut query_id, None, principal);
        actions.append_id(&mut query_id, None, action);
        types.append_id(&mut query_id, None, resource_type);
        ids.append_id(&mut query_id, None, resource_id);

        let mut attr_row = index % attr_count;
        let mut attrs = Vec::with_capacity(attributes.len());
        for &(key, ref axis) in &attributes {
            let value = axis.select(&mut attr_row);
            axis.append_id(&mut query_id, Some(key), value);
            attrs.push((key.to_owned(), value.to_owned()));
        }
        if query_id.is_empty() {
            query_id = format!("query-{index}");
        }

        queries.push(MatrixQuery {
            principal: principal.to_owned(),
            action: action.to_owned(),
            resource_type: resource_type.to_owned(),
            resource_id: resource_id.to_owned(),
            attrs,
            query_id,
        });
    }
    Ok(ExpandedMatrix {
        queries,
        dimensions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_alternatives() {
        let alts = parse_alternatives("alice|bob", 1024).unwrap();
        assert_eq!(alts, vec!["alice", "bob"]);
    }

    #[test]
    fn test_bracket_expansion() {
        let alts = parse_alternatives("alice[admins|webmasters]", 1024).unwrap();
        assert_eq!(alts, vec!["alice[admins]", "alice[webmasters]"]);
    }

    #[test]
    fn test_bracket_with_commas() {
        let alts = parse_alternatives("alice[admins|webmasters,users]", 1024).unwrap();
        assert_eq!(alts, vec!["alice[admins]", "alice[webmasters,users]"]);
    }

    #[test]
    fn test_no_expansion() {
        let alts = parse_alternatives("alice", 1024).unwrap();
        assert_eq!(alts, vec!["alice"]);
    }

    #[test]
    fn matrix_limit_applies_before_materializing_products() {
        let limit = RequestLimits::default().max_batch_size;
        let ids = (0..limit)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join("|");
        let full = prepare_matrix("alice", "read", "Doc", &ids, vec![]).unwrap();
        assert_eq!(full.queries.len(), limit);
        assert_eq!(full.dimensions, [1, 1, 1, limit, 1]);

        let attrs = (0..65)
            .map(|i| (format!("key{i}"), "a|b".to_owned()))
            .collect();
        for result in [
            expand_matrix("alice", "read", "Doc", &format!("{ids}|extra"), vec![]),
            expand_matrix("alice|bob", "read", "Doc", &ids, vec![]),
            expand_matrix("alice", "read", "Doc", &"[a|b]".repeat(65), vec![]),
            expand_matrix("alice", "read", "Doc", "one", attrs),
        ] {
            assert!(result.unwrap_err().to_string().contains("Split"));
        }
    }

    #[test]
    fn malformed_alternatives_are_not_silently_reinterpreted() {
        for input in [
            "|one", "one|", "one||two", "one[]", "[[a]]", "[a|]", "a[", "a]", "a\\",
        ] {
            assert!(parse_alternatives(input, 1024).is_err(), "{input}");
        }
        let attrs = vec![("x".into(), "1".into()), ("x".into(), "2".into())];
        assert!(expand_matrix("a", "b", "c", "d", attrs).is_err());
    }

    #[test]
    fn escaped_delimiters_stay_literal_and_do_not_inflate_the_preview() {
        let matrix = prepare_matrix(
            r"alice[dev\|ops|admins]",
            "read",
            "Doc",
            r"é\[x\|y\]\\z",
            vec![],
        )
        .unwrap();
        assert_eq!(matrix.dimensions, [2, 1, 1, 1, 1]);
        assert_eq!(matrix.queries[0].principal, "alice[dev|ops]");
        assert_eq!(matrix.queries[0].resource_id, r"é[x|y]\z");
        assert_eq!(matrix.queries[0].query_id, r"alice[dev\|ops]");
    }

    #[test]
    fn preserve_namespaces_and_first_attribute_fastest_order() {
        let matrix = prepare_matrix(
            "A::User::alice|B::User::alice",
            "X::Action::read|Y::Action::read",
            "Doc",
            "1",
            vec![("one".into(), "a|b".into()), ("two".into(), "c|d".into())],
        )
        .unwrap();
        assert_eq!(matrix.dimensions, [2, 2, 1, 1, 4]);
        let ids: HashSet<_> = matrix.queries.iter().map(|row| &row.query_id).collect();
        assert_eq!(ids.len(), 16);
        assert_eq!(
            matrix.queries[1].query_id,
            "A::User::alice|X::Action::read|one=b|two=c"
        );
        assert_eq!(
            matrix.queries[2].query_id,
            "A::User::alice|X::Action::read|one=a|two=d"
        );
    }

    #[test]
    fn test_multiple_principals() {
        let queries = expand_matrix("alice|bob", "Read", "Document", "doc1", vec![]).unwrap();
        assert_eq!(queries.len(), 2);
        assert_eq!(queries[0].principal, "alice");
        assert_eq!(queries[1].principal, "bob");
    }

    #[test]
    fn test_cartesian_product() {
        let queries = expand_matrix("alice|bob", "Read|Write", "Document", "doc1", vec![]).unwrap();
        assert_eq!(queries.len(), 4); // 2 principals × 2 actions
        assert_eq!(queries[0].principal, "alice");
        assert_eq!(queries[0].action, "Read");
        assert_eq!(queries[1].principal, "bob");
        assert_eq!(queries[1].action, "Read");
        assert_eq!(queries[2].principal, "alice");
        assert_eq!(queries[2].action, "Write");
        assert_eq!(queries[3].principal, "bob");
        assert_eq!(queries[3].action, "Write");
    }
}
