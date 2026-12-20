import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {pathToFileURL} from 'node:url';

export function serve(port = 0) {
  const server = createServer(async (req,res) => {
    const path = req.url.split('?')[0];
    const files = new Map([
      ['/', ['examples/index.html','text/html']],
      ['/controls.js',['controls.js','text/javascript']],
      ['/index.js',['index.js','text/javascript']],
      ['/pkg/lemma_charts.js',['pkg/lemma_charts.js','text/javascript']],
      ['/pkg/lemma_charts_bg.wasm',['pkg/lemma_charts_bg.wasm','application/wasm']]
    ]);
    try {
      const [file,type] = files.get(path);
      const body = await readFile(new URL('../'+file,import.meta.url));
      res.writeHead(200, {'content-type': type}).end(body);
    } catch { res.writeHead(404).end(); }
  });
  return server.listen(port,'127.0.0.1',()=>console.log('http://127.0.0.1:'+server.address().port));
}
if (import.meta.url === pathToFileURL(process.argv[1]).href) serve(Number(process.env.PORT ?? 4178));
