import React, { useState } from 'react'
import { initWasm } from './wasmLoader'
import { AssetPreview } from './views/AssetImage'
import {WatchfacePreview} from "./views/WatchfacePreview";

export default function App() {
  const [wasm, setWasm] = useState<any>(null)
  const [handle, setHandle] = useState<any>(null) // Храним указатель на память WASM!

  async function ensureWasm() {
    if (!wasm) {
      const w = await initWasm();
      setWasm(w)
      return w
    }
    return wasm
  }

  const onFile = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (!file) return

    const w = await ensureWasm()
    const array = new Uint8Array(await file.arrayBuffer())

    try {
      if (handle) handle.free();

      const newHandle = w.parse_watchface_wasm(array);
      console.log('got handle', newHandle.getManifest());
      setHandle(newHandle);

    } catch (err) {
      console.error('parse failed', err)
      alert('parse failed: ' + err)
    }
  }

  return (
      <div className="app" style={{ padding: '20px', display: 'flex', gap: '40px' }}>
        <div>
          <h1>Watchface Studio</h1>
          <input type="file" accept=".zip,.bin" onChange={onFile} />

          <section style={{ marginTop: '20px' }}>
            {handle && <WatchfacePreview handle={handle} />}
          </section>
        </div>
      </div>
  )
}