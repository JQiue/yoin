interface Props {
  size?: number;
  strokeWidth?: number;
  fill?: string;
  className?: string;
}

/** A cat face wearing a masquerade mask, used for anonymous comments. */
export const MaskedCatIcon = ({
  size = 24,
  strokeWidth = 2,
  className = "",
}: Props) => (
  <svg
    aria-hidden="true"
    className={`lucide ${className}`}
    fill="none"
    height={size}
    stroke="currentColor"
    strokeLinecap="round"
    strokeLinejoin="round"
    strokeWidth={strokeWidth}
    viewBox="0 0 24 24"
    width={size}
    xmlns="http://www.w3.org/2000/svg"
  >
    <path d="M5 9 4 3l4.6 3a7.5 7.5 0 0 1 6.8 0L20 3l-1 6" />
    <path d="M5 9c-1.3 1.3-2 3-2 4.8C3 18 7 21 12 21s9-3 9-7.2c0-1.8-.7-3.5-2-4.8" />
    <path d="M5.2 12.2c1.8-1 4.1-.9 5.6.4.7.6 1.7.6 2.4 0 1.5-1.3 3.8-1.4 5.6-.4 1.1.6 1.4 2.2.7 3.3-.9 1.5-2.8 2.1-4.5 1.4-1.1-.5-2-1.3-2.7-2.3-.4-.5-1.2-.5-1.6 0-.7 1-1.6 1.8-2.7 2.3-1.7.7-3.6.1-4.5-1.4-.7-1.1-.4-2.7.7-3.3Z" />
    <circle cx="9" cy="13.8" fill="currentColor" r="0.6" stroke="none" />
    <circle cx="15" cy="13.8" fill="currentColor" r="0.6" stroke="none" />
  </svg>
);
