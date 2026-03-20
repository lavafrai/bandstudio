import React, { useEffect, useRef, useState } from 'react';


interface WasmHandle {
    getManifest(): any;
    getImageData(id: number): Uint8Array | undefined;
    getImageInfo(id: number): { width: number; height: number } | null;
    getImageListData(listId: number, index: number): Uint8Array | undefined;
    free(): void;
}


export function WatchfacePreview({ handle }: { handle: WasmHandle }) {
    const canvasRef = useRef<HTMLCanvasElement>(null);
    const [manifest, setManifest] = useState<any>(null);

    // Два независимых кеша для GPU текстур
    const imageCache = useRef<Map<number, ImageBitmap>>(new Map());
    const imageListCache = useRef<Map<number, ImageBitmap[]>>(new Map());

    useEffect(() => {
        if (!handle) return;

        let isCancelled = false;
        const mf = handle.getManifest();
        setManifest(mf);

        async function cacheImages() {
            // Очищаем старые кеши
            imageCache.current.forEach(bmp => bmp.close());
            imageCache.current.clear();
            imageListCache.current.forEach(list => list.forEach(bmp => bmp.close()));
            imageListCache.current.clear();

            // 1. Кешируем одиночные изображения
            const idsToLoad = new Set<number>();
            if (mf.widgets) {
                mf.widgets.forEach((w: any) => {
                    if (w.image_id !== undefined) idsToLoad.add(w.image_id);
                });
            }

            for (const id of idsToLoad) {
                if (isCancelled) break;
                const info = handle.getImageInfo(id);
                const pixels = handle.getImageData(id);

                if (info && pixels && !isCancelled) {
                    const clamped = new Uint8ClampedArray(pixels);
                    const imgData = new ImageData(clamped, info.width, info.height);
                    const bitmap = await createImageBitmap(imgData);
                    imageCache.current.set(id, bitmap);
                }
            }

            // 2. Кешируем списки изображений (для DigitalNum)
            if (mf.image_lists) {
                for (const[listIdStr, listMeta] of mf.image_lists.entries()) {
                    if (isCancelled) break;
                    const listId = parseInt(listIdStr, 10);
                    const bitmaps: ImageBitmap[] = [];
                    const items = listMeta as any[];

                    for (let i = 0; i < items.length; i++) {
                        const info = items[i];
                        const pixels = handle.getImageListData(listId, i);

                        if (info && pixels && !isCancelled) {
                            const clamped = new Uint8ClampedArray(pixels);
                            const imgData = new ImageData(clamped, info.width, info.height);
                            const bitmap = await createImageBitmap(imgData);
                            bitmaps.push(bitmap);
                        }
                    }
                    imageListCache.current.set(listId, bitmaps);
                }
            }

            // Запускаем отрисовку после кеширования
            drawFrame();
        }

        cacheImages();

        return () => {
            isCancelled = true;
        };
    }, [handle]);

    const drawFrame = () => {
        const canvas = canvasRef.current;
        if (!canvas || !manifest) return;

        const ctx = canvas.getContext('2d');
        if (!ctx) return;

        // Очищаем фон (черный)
        ctx.fillStyle = '#000';
        ctx.fillRect(0, 0, canvas.width, canvas.height);

        if (manifest.widgets) {
            for (const w of manifest.widgets) {

                // --- Отрисовка обычных картинок (Фон, Иконки) ---
                if (w.type === 'Image' && w.image_id !== undefined) {
                    const bitmap = imageCache.current.get(w.image_id);
                    if (bitmap) {
                        ctx.drawImage(bitmap, w.x, w.y);
                    }
                }

                // --- Отрисовка цифр (DigitalNum) ---
                if (w.type === 'DigitalNum') {
                    const listBitmaps = imageListCache.current.get(w.list_id);
                    if (listBitmaps && listBitmaps.length > 0) {
                        // Получаем строковое значение (например, "12" для часов)
                        let valStr = getMetricValue(w.data_src);

                        // Ограничиваем количество символов согласно настройкам виджета
                        const digitsCount = Math.min(valStr.length, w.digits);
                        valStr = valStr.substring(0, digitsCount);

                        // Считаем общую ширину текста (предполагаем, что шрифт моноширинный)
                        const charWidth = listBitmaps[0].width;
                        const totalWidth = digitsCount * charWidth;

                        // Вычисляем X с учетом выравнивания (Alignment)
                        let startX = w.x;
                        if (w.alignment === 1) {
                            // Right (Вправо)
                            startX = w.x - totalWidth;
                        } else if (w.alignment === 2) {
                            // Center (По центру)
                            startX = w.x - totalWidth / 2;
                        }

                        // Отрисовываем каждую цифру по очереди
                        for (let i = 0; i < digitsCount; i++) {
                            const char = valStr[i];
                            let imgIndex = parseInt(char, 10);

                            // Защита от NaN (если в строке есть символ '-' или пробел)
                            if (isNaN(imgIndex)) imgIndex = 0;

                            if (imgIndex < listBitmaps.length) {
                                ctx.drawImage(
                                    listBitmaps[imgIndex],
                                    Math.floor(startX + i * charWidth),
                                    w.y
                                );
                            }
                        }
                    }
                }
            }
        }
    };

    // Анимационный цикл (60 FPS)
    useEffect(() => {
        if (!manifest) return;

        let frameId: number;
        const tick = () => {
            drawFrame();
            // Запрашиваем следующий кадр (циферблат "оживет", время пойдет)
            frameId = requestAnimationFrame(tick);
        };
        tick();

        return () => cancelAnimationFrame(frameId);
    }, [manifest]);

    return (
        <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center' }}>
            <h2>Emulation</h2>
            <canvas
                ref={canvasRef}
                width={192}
                height={490}
                style={{
                    border: '1px solid #333',
                    borderRadius: '50px',
                    boxShadow: '0 4px 12px rgba(0,0,0,0.2)',
                    backgroundColor: '#000'
                }}
            />
        </div>
    );
}


function getMetricValue(dataSrc: string): string {
    const now = new Date();
    switch (dataSrc) {
        // --- Время ---
        case "0811": return now.getHours().toString().padStart(2, '0');
        case "1011": return now.getMinutes().toString().padStart(2, '0');
        case "1811": return now.getSeconds().toString().padStart(2, '0');

        // --- Дата ---
        case "0812": return now.getFullYear().toString();
        case "1012": return (now.getMonth() + 1).toString().padStart(2, '0');
        case "1812": return now.getDate().toString().padStart(2, '0');
        case "2012": return now.getDay().toString(); // 0-6

        // --- Фитнес и Здоровье ---
        case "0821": return "10532"; // Шаги (Mock)
        case "1021": return "80";    // Прогресс шагов в %
        case "0822": return "115";   // Пульс
        case "0823": return "350";   // Калории
        case "0825": return "98";    // SpO2

        // --- Система ---
        case "0841": return "85";    // Батарея

        default: return "0";
    }
}
