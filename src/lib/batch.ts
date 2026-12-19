// Runs one task per item, one after another, and keeps going when an item fails.
export interface BatchOutcome<I, T> {
    succeeded: { item: I; value: T }[];
    failed: { item: I; error: unknown }[];
}

export async function runBatch<I, T>(items: I[], task: (item: I) => Promise<T>, onProgress: (done: number) => void): Promise<BatchOutcome<I, T>> {
    const outcome: BatchOutcome<I, T> = { succeeded: [], failed: [] };
    for (const [index, item] of items.entries()) {
        try {
            outcome.succeeded.push({ item, value: await task(item) });
        } catch (error) {
            outcome.failed.push({ item, error });
        }
        onProgress(index + 1);
    }
    return outcome;
}
