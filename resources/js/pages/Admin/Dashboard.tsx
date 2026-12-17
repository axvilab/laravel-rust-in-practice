import { Deferred, Form, usePage } from '@inertiajs/react';

type Stats = {
    published: number;
    drafts: number;
    subscribers: number;
    comments_this_week: number;
};

type RecentComment = {
    author_name: string;
    body: string;
    post_title: string;
};

type Props = {
    stats: Stats;
    recent_comments?: RecentComment[];
};

function StatCard({ label, value }: { label: string; value: number }) {
    return (
        <div className="rounded-lg border border-stone-200 p-4">
            <div className="text-3xl font-semibold">{value}</div>
            <div className="text-sm text-stone-500">{label}</div>
        </div>
    );
}

export default function Dashboard({ stats, recent_comments }: Props) {
    const { flash } = usePage();
    const toast = typeof flash.toast === 'string' ? flash.toast : null;

    return (
        <main className="mx-auto max-w-3xl space-y-8 p-6">
            <div className="flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Dashboard</h1>
                <a href="/admin/posts" className="text-orange-700 underline">
                    To posts
                </a>
            </div>

            {toast && <p className="rounded bg-green-50 p-3 text-green-800">{toast}</p>}

            <section className="grid grid-cols-2 gap-4 sm:grid-cols-4">
                <StatCard label="published" value={stats.published} />
                <StatCard label="drafts" value={stats.drafts} />
                <StatCard label="subscribers" value={stats.subscribers} />
                <StatCard label="comments this week" value={stats.comments_this_week} />
            </section>

            <section>
                <h2 className="mb-2 text-lg font-semibold">Latest comments</h2>
                <Deferred data="recent_comments" fallback={<p className="text-stone-500">Loading…</p>}>
                    <ul className="space-y-2">
                        {recent_comments?.map((comment, index) => (
                            <li key={index} className="border-l-2 border-stone-200 pl-3">
                                <strong>{comment.author_name}</strong> on “{comment.post_title}”: {comment.body}
                            </li>
                        ))}
                        {recent_comments?.length === 0 && <li className="text-stone-500">Quiet so far.</li>}
                    </ul>
                </Deferred>
            </section>

            <section>
                <h2 className="mb-2 text-lg font-semibold">Quick draft</h2>
                <Form action="/admin/drafts" method="post" resetOnSuccess className="space-y-3">
                    {({ errors, processing, validate }) => (
                        <>
                            <div>
                                <input
                                    name="title"
                                    placeholder="Title"
                                    onBlur={() => validate('title')}
                                    className="w-full rounded border p-2"
                                />
                                {errors.title && <p className="text-sm text-red-700">{errors.title}</p>}
                            </div>
                            <div>
                                <textarea name="body" placeholder="Post idea…" className="w-full rounded border p-2" />
                                {errors.body && <p className="text-sm text-red-700">{errors.body}</p>}
                            </div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-orange-700 px-4 py-2 text-white disabled:opacity-50"
                            >
                                {processing ? 'Saving…' : 'Save draft'}
                            </button>
                        </>
                    )}
                </Form>
            </section>
        </main>
    );
}
