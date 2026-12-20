// A site can live at the top of a domain or in a folder of it, for example
// https://example.com/docs/chart/. For a folder, set NEXT_PUBLIC_BASE_PATH to
// its path ("/docs/chart") before the build. Leave it unset for the top.
const basePath = process.env.NEXT_PUBLIC_BASE_PATH || '';

// Next.js sends anonymous usage numbers to its makers. They call it
// telemetry. This line stops it, on every system.
process.env.NEXT_TELEMETRY_DISABLED = '1';

/** @type {import('next').NextConfig} */
export default {
  // Write plain files to out/. Any web server can host them. No Node.js
  // server is needed after the build.
  output: 'export',
  // Next.js puts this path in front of every script, style and
  // WebAssembly address.
  basePath,
  // `next dev` writes a file named AGENTS.md with notes for AI coding tools.
  // The example does not need that file.
  agentRules: false
};
