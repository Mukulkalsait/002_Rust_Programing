You’re actually at a good stage to start watching Jon Gjengset. You don't need to master every advanced Rust feature first.

Since you're already writing Rust, exploring `libc`, and working through operating-system concepts from OSTEP, I'd recommend using Jon's videos to understand how Rust works underneath the abstractions, rather than starting another beginner course.

His Crust of Rust series is particularly good for this. He goes deep into language features by building working implementations and explaining the design decisions. Some videos are several hours long, so you should approach them selectively.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.patreon.com\&sz=32)

Patreon+2



## 1. Your starting playlist

[Decrusting the tracing crate | Jon Gjengset](https://images.openai.com/static-rsc-4/lLOXWu1AQXRwMQRvBMK8QjvOX7GLk1sEymi7-BjsfSosfyRrOJuaYb6drKTudnmQ2ltGn25zpMn2U5hW7KhFPS70PfxgVPmTToBYkLvf9tDXrLAaPQ-WLNi0P5Es0jx2Z23XNvT4hbuQMG3z29enCuFemmc2EkIvA12XCgrUrNY?purpose=inline)

1\. Lifetime Annotations

Start here

Learn how lifetimes describe relationships between references, why lifetime annotations are needed, and how the compiler reasons about borrowed data.

Prerequisite: basic ownership and borrowing.

[Open Crust of Rust playlist](https://www.youtube.com/playlist?list=PLqbS7AVVErFiWDOAVrPt7aYmnuuOLYvOa\&utm_source=chatgpt.com)

[Podcast | Rock the JVM](https://images.openai.com/static-rsc-4/cApgCLUiaf7CiXQVsJkWfvRUFfDiw2ENA1T9AcSLBP3ObHh8M9AmWcJ51VT4OWTZUlV3XzaMai9GRjQAke__vbce7qM3KMolVZHgTb03Hq6dZSwuhF0ZOqJYPQassjWUo97rJRQHjjw5YRzmoqi_r31T1qC2RU8FfKsmusaK7uk?purpose=inline)

2\. Smart Pointers and Interior Mutability

Understand `Box`, `Rc`, `RefCell`, and the ideas behind shared ownership and mutation.

Prerequisite: ownership, references, structs, enums.

[Decrusting the tokio crate (live version) | Jon Gjengset](https://images.openai.com/static-rsc-4/1amjlA00uLoM5J7HJV54XT0UALCU4mgMzC6Esg9Jp8S9f-TIS4fjDf8mHt4kBHtkyk7Anm9FxAPpP4djxfzDhW4H-Hjt_GN1fD4hf9zLgWx0K7YEnkzreEP9d_sNbirkgLXZ90xlT-HoEybaCnOg_9Xw9MkUM8R_wVLcOSob1mc?purpose=inline)

3\. Channels

Learn how Rust threads communicate by sending messages. This is a good introduction to concurrency before getting into lower-level synchronization.

Prerequisite: basic ownership and closures; a basic understanding of threads helps.

[Would a good optional GC (on a reference bases) be a good thing to Rust? - The Rust Programming Language Forum](https://images.openai.com/static-rsc-4/aDdCk8ST9WmyNce5-yhnaEAms5UAAM9k0raWbDLIgTGRm732xxjvZ7VwohKbpoh6RIK2qAGNE9wr_-iKBz_0HMJdVzEvTquaZ4Lb-ZFn572rxm7ecyZzpOMDj5kdjmZ5sI8U8wTuw4ywZCdpkr6r771OVHKACbDhzELGna-rNaU?purpose=inline)

4\. Iterators

Understand the `Iterator` trait, lazy evaluation, closures, and how iterator adapters fit together.

Prerequisite: traits, generics, closures, `Option`.

[Question about Sync and Send types - The Rust Programming Language Forum](https://images.openai.com/static-rsc-4/COAkH0ey4rzNfHOIAG0mT4O4Uy0A3h0qMqbpYmoUFFm-ZS3uY1iUfoKsUzYdbmtsPoT-ro5MlbQLqMCcxKuAAXg5rDRDFlR3vh5ndJdg0K2O6l8PVwg1hVy5X8R_VLLsSFM6-Dafzy7oaFKfpyqViql3rEz3mlbV_Zuearq_Bmo?purpose=inline)

5\. Send and Sync

Learn the traits that determine whether values can safely move between threads or be shared across threads. This is essential for understanding Rust concurrency.

Prerequisite: ownership, borrowing, and basic thread concepts.

6\. Atomics and Memory Ordering

Save this for later. It covers low-level synchronization and what guarantees concurrent operations provide.

Prerequisite: threads, `Send`/`Sync`, shared state, and basic synchronization.

These are topics from the Crust of Rust series; use the [playlist](https://www.youtube.com/playlist?list=PLqbS7AVVErFiWDOAVrPt7aYmnuuOLYvOa\&utm_source=chatgpt.com) to locate the corresponding episodes.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+2



## 2. What you need to know before starting

You don't need to be equally strong in everything. Use this as a readiness check.

### Rust readiness checklist

6 of 6

Ownership and borrowing

Understand moves, references, and mutable borrowing.

Structs, enums, Option and Result

Be comfortable modelling data and handling errors.

Traits and generics

Know what a trait is and how generic functions work.

Closures and iterators

Recognize closures and methods like map, filter and collect.

Box, Rc and Arc

Know roughly what heap allocation and shared ownership mean.

Threads and synchronization

Know what a thread is; detailed synchronization knowledge can come later.

You're ready to start. Any unchecked topic can be learned when it becomes relevant.

You do not need to master lifetimes, multithreading, pinning, or atomics beforehand. Those are precisely the subjects you can learn from the series.

## 3. How I'd approach it in your case

- Watch one topic at a time, not the entire channel chronologically.
- Keep your Rust project open and reproduce the important examples yourself.
- When you encounter an unfamiliar concept, pause and experiment with a small example.
- Don't worry if you understand only 60–70% on the first viewing. Revisit the difficult parts later.

One important distinction: understanding how to use a feature is different from understanding how it works internally. You can use `Arc` without understanding memory ordering, for example. Jon often teaches that deeper layer.

My recommendation is to start with Lifetime Annotations, then Smart Pointers, then Channels. That gives you a sensible progression through borrowing, ownership, and concurrency without requiring you to master everything first.

And don't skip the videos just because the title sounds advanced. If the first few minutes are understandable and you can follow the code, keep going. If the entire discussion depends on unfamiliar concepts, note those concepts and return after filling the specific gap.
