import { describe, expect, it } from 'vitest';
import { digitIndex, moveSelection } from './keys';

describe('teclado', () => {
  it('setas, Home, End e páginas ficam dentro da lista', () => {
    expect(moveSelection(0, 'ArrowDown', 10)).toBe(1);
    expect(moveSelection(9, 'ArrowDown', 10)).toBe(9);
    expect(moveSelection(0, 'ArrowUp', 10)).toBe(0);
    expect(moveSelection(4, 'Home', 10)).toBe(0);
    expect(moveSelection(4, 'End', 10)).toBe(9);
    expect(moveSelection(4, 'PageDown', 10)).toBe(9);
    expect(moveSelection(4, 'PageUp', 10)).toBe(0);
    expect(moveSelection(3, 'a', 10)).toBe(3);
    expect(moveSelection(0, 'ArrowDown', 0)).toBe(0);
  });
  it('1 a 9 e 0 viram as posições 0 a 9', () => {
    expect(digitIndex('1')).toBe(0);
    expect(digitIndex('9')).toBe(8);
    expect(digitIndex('0')).toBe(9);
    expect(digitIndex('a')).toBeNull();
    expect(digitIndex('F1')).toBeNull();
  });
});
