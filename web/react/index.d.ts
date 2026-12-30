import type { CSSProperties, JSX } from 'react';
export interface CalculatorProps {
  className?: string;
  style?: CSSProperties;
  /** take the keyboard at once, for a calculator opened in a popup */
  autoFocus?: boolean;
}
export default function Calculator(props: CalculatorProps): JSX.Element;
