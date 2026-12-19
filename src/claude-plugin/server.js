#!/usr/bin/env node
// TakeoffDesk plugin for Claude Desktop and Claude Code (an MCP server over stdio).
// It talks to the TakeoffDesk app running on this computer through a private local
// connection (127.0.0.1 plus a secret key that TakeoffDesk writes to
// ~/.takeoffdesk/claude-bridge.json). Nothing is sent anywhere else.
'use strict';
const fs = require('fs'), os = require('os'), path = require('path'), http = require('http');
const VERSION = '1.0.0';
const BRIDGE = path.join(os.homedir(), '.takeoffdesk', 'claude-bridge.json');
const NOT_OPEN = 'TakeoffDesk is not open on this computer. Ask the user to open TakeoffDesk (version 2.6 or later) with their job, then try again.';

const s = (props, req) => ({ type: 'object', properties: props || {}, required: req || [] });
const PART = { type: 'object', properties: { name: { type: 'string' }, formula: { type: 'string', description: 'TakeoffDesk formula, e.g. Area*1.1, Length*2.4/0.6, Count' }, unit: { type: 'string' }, rate: { type: 'string', description: 'Material rate per unit' } }, required: ['name', 'formula'] };
const TOOLS = [
  { name: 'get_job', description: 'Summary of the takeoff job open in TakeoffDesk: job name, units, pages and their scales, and every takeoff item with its type, folder, quantity, waste, rate and price. Call this first.', inputSchema: s() },
  { name: 'list_items', description: 'Detailed quantities for the takeoff items (all, or one folder or type): quantities incl. waste, units, rates, costs, and the material/labour parts with their quantities.', inputSchema: s({ folder: { type: 'string' }, type: { type: 'string', enum: ['area', 'linear', 'count'] } }) },
  { name: 'view_page', description: 'Get a picture of a drawing page with the takeoff drawn on it, to read the drawing. Page is a page number (1 = first), page name, or empty for the page open now.', inputSchema: s({ page: { type: 'string' }, max_size: { type: 'number', description: 'Longest side in pixels, 600-2000 (default 1568)' } }) },
  { name: 'create_item', description: 'Create a new takeoff item in TakeoffDesk (the user then draws its shapes on the drawing). The user can press Undo.', inputSchema: s({ name: { type: 'string' }, type: { type: 'string', enum: ['area', 'linear', 'count'] }, group: { type: 'string', description: 'Folder' }, depth: { type: 'string' }, height: { type: 'string' }, thickness: { type: 'string' }, waste: { type: 'string', description: 'Percent' }, rate: { type: 'string' }, parts: { type: 'array', items: PART } }, ['name', 'type']) },
  { name: 'add_parts', description: 'Add material or labour parts to an existing takeoff item. The user can press Undo.', inputSchema: s({ item: { type: 'string', description: 'Exact item name' }, parts: { type: 'array', items: PART } }, ['item', 'parts']) },
  { name: 'set_item_values', description: 'Change values of an existing takeoff item: depth, height, thickness, waste %, rate, markup %, folder. The user can press Undo.', inputSchema: s({ item: { type: 'string' }, depth: { type: 'string' }, height: { type: 'string' }, thickness: { type: 'string' }, waste: { type: 'string' }, rate: { type: 'string' }, markup: { type: 'string' }, group: { type: 'string' } }, ['item']) },
  { name: 'add_note', description: 'Put a text note on a drawing page (for example to flag something to check). x and y are 0-1 across and down the page (default top left).', inputSchema: s({ text: { type: 'string' }, page: { type: 'string' }, x: { type: 'number' }, y: { type: 'number' } }, ['text']) },
  { name: 'show_item', description: 'Select a takeoff item in TakeoffDesk and zoom the drawing to it, so the user can see it.', inputSchema: s({ item: { type: 'string' } }, ['item']) },
  { name: 'get_boq', description: 'Bill of quantities rows of the job (as exported to Excel), as a table.', inputSchema: s() }
];

function bridge() { try { return JSON.parse(fs.readFileSync(BRIDGE, 'utf8')); } catch (e) { return null; } }
function call(name, args) {
  return new Promise((resolve, reject) => {
    const b = bridge(); if (!b || !b.port || !b.token) return reject(new Error(NOT_OPEN));
    const data = JSON.stringify({ name, args: args || {} });
    const req = http.request({ host: '127.0.0.1', port: b.port, path: '/call', method: 'POST', timeout: 130000,
      headers: { 'content-type': 'application/json', 'content-length': Buffer.byteLength(data), authorization: 'Bearer ' + b.token } }, res => {
      let body = ''; res.setEncoding('utf8'); res.on('data', c => body += c);
      res.on('end', () => {
        if (res.statusCode === 403) return reject(new Error('TakeoffDesk refused the connection. Ask the user to close and reopen TakeoffDesk, then try again.'));
        if (res.statusCode !== 200) return reject(new Error('TakeoffDesk answered with an error (' + res.statusCode + ').'));
        try { resolve(JSON.parse(body)); } catch (e) { reject(new Error('TakeoffDesk sent an answer that could not be read.')); }
      });
    });
    req.on('error', () => reject(new Error(NOT_OPEN)));
    req.on('timeout', () => { req.destroy(); reject(new Error('TakeoffDesk took too long to answer.')); });
    req.end(data);
  });
}
const send = m => process.stdout.write(JSON.stringify(m) + '\n');
const ok = (id, result) => send({ jsonrpc: '2.0', id, result });
async function onMessage(m) {
  if (!m || typeof m !== 'object') return;
  const id = m.id;
  switch (m.method) {
    case 'initialize':
      return ok(id, { protocolVersion: (m.params && m.params.protocolVersion) || '2025-06-18', capabilities: { tools: { listChanged: false } }, serverInfo: { name: 'takeoffdesk', title: 'TakeoffDesk', version: VERSION },
        instructions: 'TakeoffDesk is quantity takeoff software. Use get_job first, view_page to read drawings, and the change tools only when the user asks for changes. Quantities come from shapes the user draws; you cannot draw shapes. Mention item names exactly as they are in the job.' });
    case 'ping': return ok(id, {});
    case 'tools/list': return ok(id, { tools: TOOLS });
    case 'resources/list': return ok(id, { resources: [] });
    case 'prompts/list': return ok(id, { prompts: [] });
    case 'tools/call': {
      const name = m.params && m.params.name, args = (m.params && m.params.arguments) || {};
      if (!TOOLS.some(t => t.name === name)) return ok(id, { content: [{ type: 'text', text: 'Unknown tool: ' + name }], isError: true });
      try {
        const r = await call(name, args);
        if (r.error) return ok(id, { content: [{ type: 'text', text: String(r.error) }], isError: true });
        const content = [];
        if (r.text) content.push({ type: 'text', text: String(r.text) });
        if (r.image) content.push({ type: 'image', data: r.image, mimeType: r.mime || 'image/jpeg' });
        if (!content.length) content.push({ type: 'text', text: 'Done.' });
        return ok(id, { content });
      } catch (e) { return ok(id, { content: [{ type: 'text', text: e.message }], isError: true }); }
    }
    default:
      if (id !== undefined && id !== null && m.method) send({ jsonrpc: '2.0', id, error: { code: -32601, message: 'Method not found: ' + m.method } });
  }
}
let buf = '';
process.stdin.setEncoding('utf8');
process.stdin.on('data', d => {
  buf += d; let i;
  while ((i = buf.indexOf('\n')) >= 0) {
    const line = buf.slice(0, i).trim(); buf = buf.slice(i + 1); if (!line) continue;
    let m; try { m = JSON.parse(line); } catch (e) { continue; }
    onMessage(m).catch(() => {});
  }
});
process.stdin.on('end', () => process.exit(0));
