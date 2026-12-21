export const SkeletonBlock = ({ className = "" }: { className?: string }) => (
  <div
    aria-hidden="true"
    className={`animate-pulse rounded-md bg-(--yo-surface-strong) opacity-70 ${className}`}
  />
);

export const SkeletonCards = ({
  count = 3,
  rows = 3,
}: {
  count?: number;
  rows?: number;
}) => (
  <div aria-busy="true" className="space-y-3">
    {Array.from({ length: count }, (_, index) => (
      <div
        key={index}
        className="rounded-lg border border-(--yo-surface-strong) bg-(--yo-surface-soft) p-4"
      >
        <SkeletonBlock className="h-4 w-1/3" />
        {Array.from({ length: rows }, (_, row) => (
          <SkeletonBlock
            key={row}
            className={`mt-3 h-3 ${row === rows - 1 ? "w-1/2" : "w-full"}`}
          />
        ))}
      </div>
    ))}
  </div>
);

export const SkeletonPanel = () => (
  <div aria-busy="true" className="space-y-4">
    <SkeletonBlock className="h-5 w-1/4" />
    <SkeletonBlock className="h-3 w-2/3" />
    <SkeletonBlock className="h-24 w-full" />
    <SkeletonBlock className="h-24 w-full" />
  </div>
);
