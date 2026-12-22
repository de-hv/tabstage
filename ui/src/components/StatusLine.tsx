import type { StatusLineContent } from '../lib/statusLine';
import { useDragSummary } from './DragDrop';

/** The line at the bottom of the window: path and the keys that apply here. */
export function StatusLine(content: StatusLineContent) {
  const dragging = useDragSummary();
  const path = dragging ? [...content.path.slice(0, 1), `move ${dragging.name}${dragging.to ? ` → ${dragging.to}` : ''}`] : content.path;
  const hints = dragging ? [{ keys: 'esc', label: 'cancel drag' }, { keys: 'release', label: 'drop' }] : content.hints;
  return (
    <footer className="status-line" aria-label="Status">
      <span className="status-line__path">
        {path.map((part, index) => (
          // A path can repeat a name (a ticket titled like its status), so the position keys it.
          <span key={`${index}-${part}`} className="status-line__part">
            {index > 0 && <i aria-hidden="true">›</i>}
            {part}
          </span>
        ))}
      </span>
      <span className="status-line__hints">
        {hints.map((hint) => (
          <span key={hint.keys}>
            <b>{hint.keys}</b>
            {hint.label}
          </span>
        ))}
      </span>
    </footer>
  );
}
