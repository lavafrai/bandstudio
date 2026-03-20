export async function initWasm(): Promise<any> {
    try {
        const wasm = await import('./wasm_pkg');
        if (typeof wasm.default === 'function') {
            await wasm.default();
        }
        return wasm;
    } catch (e) {
        console.warn('Failed to load wasm package:', e);
        throw e;
    }
}