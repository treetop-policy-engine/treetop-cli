# Matrix query expansion

The `check` command can evaluate a Cartesian product in a single authorization
batch. A batch can contain up to 1,024 requests, the SDK default. Split larger
matrices into multiple commands. A server can enforce a lower limit.

## Pipe alternatives

Quote matrix values in a shell so it passes pipes and brackets to the CLI.
In the interactive REPL, enter the alternatives directly without shell quotes.

```bash
treetop-cli check \
  --principal 'alice|bob' \
  --action 'view|edit' \
  --resource-type Photo \
  --resource-id photo1.jpg \
  --detailed
```

The CLI sends these four requests, in order.

| Query ID | Principal | Action |
| --- | --- | --- |
| `alice\|view` | alice | view |
| `bob\|view` | bob | view |
| `alice\|edit` | alice | edit |
| `bob\|edit` | bob | edit |

The order from slowest to fastest changing field is action, principal, resource
type, resource ID, then resource attributes. The first attribute changes fastest.

## Group alternatives

A principal may have one trailing group list. Separate simultaneous groups
with commas and alternative lists with pipes.

```bash
treetop-cli check \
  --principal 'DNS::User::alice[admins|webmasters,users]' \
  --action create_host \
  --resource-type Host \
  --resource-id myserver.example.com
```

This evaluates `DNS::User::alice[admins]` and
`DNS::User::alice[webmasters,users]`. Omit brackets for a principal without
groups. Empty groups, nested brackets and unmatched delimiters are errors.
In other values, bracket expansion keeps the brackets. For example,
`doc[1|2]` produces `doc[1]` and `doc[2]`.

## Attributes and escaping

Declare each resource attribute key once. This example generates six
requests, one per principal and department combination.

```bash
treetop-cli check \
  --principal 'alice|bob' \
  --action view \
  --resource-type Document \
  --resource-id 'file\|with\|pipes.txt' \
  --resource-attribute 'department=sales|engineering|finance' \
  --resource-attribute 'metadata=value\[with\|literal\]brackets'
```

Use `\|` for a literal pipe, `\[` and `\]` for literal brackets, and `\\`
for a literal backslash. Principal brackets remain reserved for group lists.
A dangling backslash or an empty alternative is an error.

## Output and correlation IDs

For multiple requests the CLI prints a preview, executes the batch immediately
and shows a table. Use `--json` to print the validated response without the
preview or table. With JSON output, `--timing` writes timing to stderr.

```bash
treetop-cli --json check \
  --principal 'alice|bob|charlie' \
  --action 'view|edit|delete|create_host' \
  --resource-type Photo \
  --resource-id 'photo1.jpg|photo2.jpg'
```

This submits 24 requests. Without `--json` the preview reads
`Matrix: Generating 24 permutations: 3 principals × 4 actions × 2 resource-ids`.

Treat correlation IDs as opaque. They include only varying fields, preserve
namespaces and escape literal pipes and backslashes. A single request uses
`query-0`. Avoid duplicate alternatives, which can produce duplicate IDs
that the SDK rejects.
