import { useEffect, useState } from 'react';

/** Width of a cell if the font is not measurable (JetBrains Mono at 13px). */
const FALLBACK_CELL = 7.8;

function cellWidth(): number {
  const probe = document.createElement('span');
  probe.textContent = '0'.repeat(20);
  probe.style.cssText = 'position:absolute;visibility:hidden;white-space:pre;font:inherit';
  document.body.append(probe);
  const width = probe.getBoundingClientRect().width / 20;
  probe.remove();
  return width > 0 ? width : FALLBACK_CELL;
}

/** How many character cells fit in the window's width. */
export function useColumns(): number {
  const measure = () => Math.floor(window.innerWidth / cellWidth());
  const [columns, setColumns] = useState(measure);

  useEffect(() => {
    const update = () => setColumns(measure());
    window.addEventListener('resize', update);
    // The first measure may use a fallback font; measure again once the real one is loaded.
    void document.fonts?.ready.then(update);
    return () => window.removeEventListener('resize', update);
  }, []);

  return columns;
}
