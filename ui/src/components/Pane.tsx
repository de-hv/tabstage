import type { ReactNode, Ref } from 'react';

interface Props {
  /** The key that focuses it: 1, 2 or 3. */
  number: number;
  title: ReactNode;
  focused: boolean;
  onFocus: () => void;
  className?: string;
  /** The scrolling area, for keys that scroll it. */
  bodyRef?: Ref<HTMLDivElement>;
  children: ReactNode;
}

/** A bordered pane whose title sits on its border; the focused one is drawn in the main color. */
export function Pane({
  number,
  title,
  focused,
  onFocus,
  className = '',
  bodyRef,
  children,
}: Props) {
  return (
    <fieldset className={`pane ${className}`} data-focused={focused} onMouseDown={onFocus}>
      <legend className="pane__title">
        [{number}] {title}
      </legend>
      <div className="pane__body" ref={bodyRef}>
        {children}
      </div>
    </fieldset>
  );
}
