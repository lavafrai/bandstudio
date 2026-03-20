import React, { useEffect, useState } from 'react';

type AssetImage = {
    // RGBA8888 raw pixel data
    data: Uint8Array;
    width: number;
    height: number;
};

export function AssetPreview({ asset }: { asset: AssetImage }) {
    const [src, setSrc] = useState<string | null>(null);

    useEffect(() => {
        let cancelled = false;
        let revokedObjectUrl: string | null = null;

        async function makePreview() {
            setSrc(null);
            
            if (asset.width > 0 && asset.height > 0 && asset.data) {
                try {
                    const canvas = document.createElement('canvas');
                    canvas.width = asset.width;
                    canvas.height = asset.height;
                    const ctx = canvas.getContext('2d');
                    
                    if (ctx) {
                        const clampedData = new Uint8ClampedArray(asset.data);
                        const imageData = new ImageData(clampedData, asset.width, asset.height);
                        ctx.putImageData(imageData, 0, 0);

                        canvas.toBlob((blob) => {
                            if (!cancelled && blob) {
                                const url = URL.createObjectURL(blob);
                                revokedObjectUrl = url;
                                setSrc(url);
                            }
                        });
                    }
                } catch (e) {
                    console.error('Failed to create asset preview', e);
                }
            }
        }

        makePreview();

        return () => {
            cancelled = true;
            if (revokedObjectUrl) {
                URL.revokeObjectURL(revokedObjectUrl);
            }
        };
    }, [asset]);

    if (!src) {
        return <div style={{ width: 200, height: 200, display: 'flex', alignItems: 'center', justifyContent: 'center', background: '#eee' }}>
            <span style={{ fontSize: 12, color: '#666' }}>Preview...</span>
        </div>;
    }

    return <img src={src} alt="asset image preview" style={{ maxWidth: 300, maxHeight: 300 }} />;
}