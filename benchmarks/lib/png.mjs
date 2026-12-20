// Read a PNG picture into raw pixels. Only what Chrome screenshots need:
// 8 bits for each color, RGB or RGBA, not interlaced.
import {inflateSync} from 'node:zlib';

export function decodePng(buffer) {
  let at = 8, width = 0, height = 0, channels = 0;
  const parts = [];
  while (at < buffer.length) {
    const size = buffer.readUInt32BE(at), type = buffer.toString('latin1', at + 4, at + 8);
    const body = buffer.subarray(at + 8, at + 8 + size);
    if (type === 'IHDR') {
      width = body.readUInt32BE(0);
      height = body.readUInt32BE(4);
      if (body[8] !== 8 || body[12] !== 0 || ![2, 6].includes(body[9])) throw new Error('PNG kind not handled');
      channels = body[9] === 6 ? 4 : 3;
    } else if (type === 'IDAT') parts.push(body);
    at += size + 12;
  }
  const raw = inflateSync(Buffer.concat(parts));
  const line = width * channels, pixels = Buffer.alloc(line * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (line + 1)], from = y * (line + 1) + 1, to = y * line;
    for (let x = 0; x < line; x++) {
      const left = x >= channels ? pixels[to + x - channels] : 0;
      const up = y ? pixels[to + x - line] : 0;
      const corner = y && x >= channels ? pixels[to + x - line - channels] : 0;
      let guess = 0;
      if (filter === 1) guess = left;
      else if (filter === 2) guess = up;
      else if (filter === 3) guess = (left + up) >> 1;
      else if (filter === 4) {
        const p = left + up - corner, a = Math.abs(p - left), b = Math.abs(p - up), c = Math.abs(p - corner);
        guess = a <= b && a <= c ? left : b <= c ? up : corner;
      }
      pixels[to + x] = (raw[from + x] + guess) & 255;
    }
  }
  return {width, height, channels, pixels};
}

/**
 * How much of the picture has the candle colors. A chart that drew its
 * candles has a clear share of both. An empty chart has none.
 */
export function inkShare(png, colors) {
  const {width, height, channels, pixels} = decodePng(png);
  const targets = colors.map(hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16)));
  const hits = targets.map(() => 0);
  for (let i = 0; i < pixels.length; i += channels) {
    targets.forEach(([r, g, b], t) => {
      if (Math.abs(pixels[i] - r) + Math.abs(pixels[i + 1] - g) + Math.abs(pixels[i + 2] - b) < 90) hits[t]++;
    });
  }
  return hits.map(count => Math.round(count / (width * height) * 1e5) / 1e5);
}
