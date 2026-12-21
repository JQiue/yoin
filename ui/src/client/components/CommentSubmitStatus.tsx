import Icon from "@/shared/components/Icon";

interface Props {
  type: string;
  msg: string;
}

export default ({ type, msg }: Props) => {
  if (!msg) return null;

  return (
    <div aria-live="polite" className="flex items-center gap-2">
      <span
        className={`flex items-center gap-1.5 rounded-md px-2 py-1 text-xs font-bold ${
          type === "success"
            ? "bg-(--yo-success-bg) text-(--yo-success)"
            : "bg-(--yo-danger-bg) text-(--yo-danger)"
        }`}
      >
        {type === "error" && <Icon name="alert" />}
        {type === "success" && <Icon name="check" />}
        {msg}
      </span>
    </div>
  );
};
