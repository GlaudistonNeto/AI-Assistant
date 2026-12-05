// Alternative reading approach that works
let mut stdout = child.stdout.take()
    .ok_or_else(|| anyhow!("MCP server stdout was already taken or not available"))?;

let mut buffer = Vec::new();
stdout.read_to_end(&mut buffer)
    .map_err(|e| anyhow!("Failed to read from server stdout: {}", e))?;

// Now we can parse the response
