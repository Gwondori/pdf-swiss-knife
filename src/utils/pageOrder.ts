// Ordering helpers for the page editor.
const ALPHABET_START = "A".charCodeAt(0);
const ALPHABET_LENGTH = 26;

// Short tag for the n-th file: A to Z, then A1 to Z1, A2 and so on.
export function fileLabel(index: number): string {
    const letter = String.fromCharCode(ALPHABET_START + (index % ALPHABET_LENGTH));
    const round = Math.floor(index / ALPHABET_LENGTH);
    return round === 0 ? letter : `${letter}${round}`;
}

// Alternates the pages of two files: first[0], second[0], first[1], second[1] and so on.
// Pages left over when one file is longer follow at the end. `reverseSecond` takes the second
// file back to front, which matches a stack of sheets flipped over to scan the other sides.
export function interleave<T>(first: T[], second: T[], reverseSecond: boolean): T[] {
    const other = reverseSecond ? [...second].reverse() : second;
    const result: T[] = [];
    for (let index = 0; index < Math.max(first.length, other.length); index += 1) {
        if (index < first.length) {
            result.push(first[index]);
        }
        if (index < other.length) {
            result.push(other[index]);
        }
    }
    return result;
}

// Returns a copy of `items` with `added` placed right after the item that has `id`.
export function insertAfter<T extends { id: string }>(items: T[], id: string, added: T): T[] {
    const index = items.findIndex((item) => item.id === id);
    if (index < 0) {
        return [...items, added];
    }
    return [...items.slice(0, index + 1), added, ...items.slice(index + 1)];
}
