# @ricemath/frame

JavaScript wrapper of the ricemath-frame WebAssembly module: plane frame and truss element mechanics
by the direct stiffness method. The package holds the module `ricemath_frame_wasm.wasm`; the wrapper
computes nothing, every number comes from the module.

```sh
npm install @ricemath/frame
```

Node 22 or later:

```js
import { load, FrameError } from '@ricemath/frame';

const m = await load(); // loads the .wasm file of the package
console.log(m.version, m.f64.fefUniform(10, 4));
try {
  m.f64.fefUniform(10, -4);
} catch (e) {
  if (e instanceof FrameError) console.log(e.status, e.code, e.input, e.reason);
}
```

`load(bytes)` with an `ArrayBuffer`, a typed array or a `WebAssembly.Module` also works. In a browser,
`load()` fetches the `.wasm` file next to `frame.js`.

Functions, arguments, results and errors: [docs/wasm.md](https://github.com/ricemath/ricemath-frame-rust/blob/dev-001/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
