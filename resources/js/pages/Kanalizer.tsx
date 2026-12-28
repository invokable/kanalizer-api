import { Form, Head } from '@inertiajs/react';

interface HistoryEntry {
    text: string;
    converted: string;
}

interface Props {
    history: HistoryEntry[];
    apiOpen: boolean;
}

export default function Kanalizer({ history, apiOpen }: Props) {
    return (
        <>
            <Head title="英単語カタカナ変換" />

            <div className="flex min-h-screen flex-col items-center bg-[#FDFDFC] p-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <main className="w-full max-w-xl">
                    <h1 className="mb-2 text-2xl font-semibold">英単語カタカナ変換</h1>
                    <p className="mb-6 text-sm leading-6 text-[#706f6c] dark:text-[#A1A09A]">
                        英単語や英文を入力すると、カタカナの読みに変換します（
                        <a
                            href="https://github.com/VOICEVOX/kanalizer"
                            target="_blank"
                            rel="noreferrer"
                            className="underline underline-offset-4 hover:text-black dark:hover:text-white"
                        >
                            VOICEVOXのkanalizer
                        </a>
                        を使用）。英文をそのまま貼っても、単語ごとに変換してスペースや句読点、改行はそのまま残します。大文字は小文字として扱い、数字や日本語はそのまま残ります。
                    </p>

                    <Form method="post" action="/kanalizer" resetOnSuccess>
                        {({ errors, processing }) => (
                            <>
                                <div className="flex items-start gap-2">
                                    <textarea
                                        name="text"
                                        placeholder="例：Hello, Kanalizer!"
                                        rows={3}
                                        autoFocus
                                        autoComplete="off"
                                        autoCapitalize="none"
                                        spellCheck={false}
                                        className="min-w-0 flex-1 rounded-sm border border-[#e3e3e0] bg-white px-3 py-2 text-base outline-none focus:border-[#1b1b18] dark:border-[#3E3E3A] dark:bg-[#161615] dark:focus:border-[#EDEDEC]"
                                    />
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="shrink-0 rounded-sm border border-black bg-[#1b1b18] px-5 py-2 text-sm text-white hover:border-black hover:bg-black disabled:opacity-50 dark:border-[#eeeeec] dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:border-white dark:hover:bg-white"
                                    >
                                        変換する
                                    </button>
                                </div>
                                {errors.text && (
                                    <p className="mt-2 text-sm text-red-600 dark:text-red-400">{errors.text}</p>
                                )}
                            </>
                        )}
                    </Form>

                    {history.length > 0 && (
                        <section className="mt-10">
                            <div className="mb-3 flex items-center justify-between">
                                <h2 className="text-base font-semibold">変換履歴</h2>
                                <Form method="post" action="/kanalizer/clear">
                                    <button
                                        type="submit"
                                        className="text-sm text-[#706f6c] underline underline-offset-4 hover:text-black dark:text-[#A1A09A] dark:hover:text-white"
                                    >
                                        履歴を消す
                                    </button>
                                </Form>
                            </div>
                            <ul className="divide-y divide-[#e3e3e0] rounded-lg bg-white shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:divide-[#3E3E3A] dark:bg-[#161615] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]">
                                {history.map((entry, index) => (
                                    <li key={`${entry.text}-${index}`} className="flex items-baseline gap-3 px-4 py-3">
                                        <span className="min-w-0 text-sm break-words whitespace-pre-wrap text-[#706f6c] dark:text-[#A1A09A]">
                                            {entry.text}
                                        </span>
                                        <span
                                            aria-hidden="true"
                                            className="shrink-0 text-[#dbdbd7] dark:text-[#3E3E3A]"
                                        >
                                            →
                                        </span>
                                        <span
                                            className={`min-w-0 break-words whitespace-pre-wrap ${index === 0 ? 'text-lg font-semibold' : 'text-base'}`}
                                        >
                                            {entry.converted}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                            <p className="mt-3 text-xs text-[#706f6c] dark:text-[#A1A09A]">
                                履歴はこのブラウザに最大10件まで保存されます。
                            </p>
                        </section>
                    )}

                    {apiOpen && (
                        <p className="mt-10 text-xs leading-5 text-[#706f6c] dark:text-[#A1A09A]">
                            APIからも利用できます。
                            <code className="mx-1 rounded bg-[#f0f0ec] px-1 py-0.5 dark:bg-[#222220]">
                                POST /api/kanalizer
                            </code>
                            に
                            <code className="mx-1 rounded bg-[#f0f0ec] px-1 py-0.5 dark:bg-[#222220]">
                                {'{"text": "kanalizer"}'}
                            </code>
                            を送ると
                            <code className="mx-1 rounded bg-[#f0f0ec] px-1 py-0.5 dark:bg-[#222220]">
                                {'{"text": "カナライザー"}'}
                            </code>
                            が返ります。
                        </p>
                    )}

                    <p className="mt-10 text-xs leading-5 text-[#706f6c] dark:text-[#A1A09A]">
                        自分で動かしたい方は、
                        <a
                            href="https://github.com/invokable/kanalizer-api"
                            target="_blank"
                            rel="noreferrer"
                            className="underline underline-offset-4 hover:text-black dark:hover:text-white"
                        >
                            GitHubのリポジトリ
                        </a>
                        をどうぞ。
                    </p>
                </main>
            </div>
        </>
    );
}
