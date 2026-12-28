export const Terminal = ({ title, command, progress = [], output }) => {
  const TYPE_MS = 38;
  const PROGRESS_MS = 90;
  const SPINNER = "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏";
  const MARKER = /\b(CRITICAL|HIGH|MEDIUM|LOW|INFORMATIONAL|FAILED|OK)\b/;

  // step counts typed characters first, then progress lines, then stops at the report.
  const typed = command.length;
  const last = typed + progress.length + 1;

  const rootRef = useRef(null);
  const screenRef = useRef(null);
  const [started, setStarted] = useState(false);
  const [step, setStep] = useState(0);
  const [copied, setCopied] = useState(false);
  const done = step >= last;

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      setStep(last);
      setStarted(true);
      return undefined;
    }
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (!entry.isIntersecting) return;
        setStarted(true);
        observer.disconnect();
      },
      { threshold: 0.35 },
    );
    observer.observe(rootRef.current);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    if (!started || done) return undefined;
    let wait = PROGRESS_MS;
    if (step === 0) wait = 500;
    else if (step < typed) wait = TYPE_MS;
    else if (step === typed) wait = 350;
    const timer = setTimeout(() => setStep(step + 1), wait);
    return () => clearTimeout(timer);
  }, [started, step, done]);

  useEffect(() => {
    if (!copied) return undefined;
    const timer = setTimeout(() => setCopied(false), 1600);
    return () => clearTimeout(timer);
  }, [copied]);

  const replay = () => {
    screenRef.current.scrollTo(0, 0);
    setStep(0);
  };

  const copy = () => {
    navigator.clipboard.writeText(command).then(
      () => setCopied(true),
      () => setCopied(false),
    );
  };

  const renderLine = (line, index) => (
    <div key={index} className="tv-term-line">
      {line.split(MARKER).map((part, i) =>
        i % 2 === 1 ? (
          <span key={i} data-marker={part.toLowerCase()}>
            {part}
          </span>
        ) : (
          part
        ),
      )}
    </div>
  );

  const progressIndex = step - typed - 1;
  const cursor = <span className="tv-term-cursor" aria-hidden="true" />;

  return (
    <div ref={rootRef} className="tv-term not-prose">
      <div className="tv-term-bar">
        <span className="tv-term-title">{title}</span>
        <div className="tv-term-actions">
          <button type="button" onClick={replay} disabled={!done}>
            Replay
          </button>
          <button type="button" onClick={copy}>
            {copied ? "Copied" : "Copy command"}
          </button>
          <span className="tv-term-status" role="status">
            {copied ? "Command copied" : ""}
          </span>
        </div>
      </div>
      <div
        ref={screenRef}
        className="tv-term-screen"
        role="region"
        aria-label={`Terminal output of ${command}`}
        aria-busy={!done}
        tabIndex={0}
      >
        <div className="tv-term-content">
          <div className="tv-term-line">
            <span className="tv-term-prompt">$ </span>
            <span className="tv-term-command">{command.slice(0, step)}</span>
            {step <= typed && cursor}
          </div>
          {!done && progressIndex >= 0 && (
            <div className="tv-term-line">
              {SPINNER[progressIndex % SPINNER.length]} {progress[progressIndex]}
            </div>
          )}
          {done && output.split("\n").map(renderLine)}
          {done && (
            <div className="tv-term-line">
              <span className="tv-term-prompt">$ </span>
              {cursor}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
