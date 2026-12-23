---
title: Jobs
sidebar_position: 4.95
slug: /manual/jobs
---

# Jobs

A job is a container that runs once and is then removed: a script over some
numbers, a render, a test. **Settings → Mesh → Jobs** starts one on a box of
your own [Docker Swarm](../in-depth/docker#swarm), or on the mesh with compute
hours you bought on the [Market](../in-depth/market). Only administrators see
it.

## Run one

Press **Run a job** and fill in the form.

- **Where** lists the boxes of your Swarm that are ready. With an edge that
  runs jobs it also offers the mesh, and your own box through the edge.
- **Image** is the container image. A box of yours takes any image. The mesh
  takes only the ones the edge's operator listed, each pinned by its digest.
- **Command** is run by the image's shell. Leave it empty for the image's own
  command.
- **vCPUs**, **Memory** and **Time limit** are the most the job may use. The
  time limit goes up to 24 hours, and a job that reaches it is stopped.

The list shows each job's state and its exit code when it is not zero.
**Output** shows the last 64 KB it printed, also while it runs. **Stop** ends
it and keeps the output.

## What a job cannot do

- It has no network, so the image has to bring everything the job needs.
- Its files are read-only, apart from 256 MiB in `/tmp` that go away with it.
- It runs as an ordinary user with no privileges.
- What it prints is the only thing you get back.

## Where jobs run

Your own Swarm needs no edge. Start the job on a box that manages the Swarm;
a box that is only a worker shows none. Your own jobs ignore the hours in
which you lend your box to others.

A job on the mesh waits for the seller's compute window to open. If the window
closes while it runs, the job is interrupted and does not start again. A job
that no box takes within a day is dropped. While the edge is down, a job that is
already running goes on until it ends or the edge is back.

## What a job on the mesh costs

Starting it takes its longest run from your compute order: vCPUs times the
time limit, rounded up to whole hours. When it ends, the hours it did not use
go back. A job that was interrupted is rounded down instead, and one that
never started costs nothing. A job on your own box is free.

## For the operator of an edge

`losos.edgeGateway.jobs.enable` turns rented jobs on, for an edge that has the
market and the mesh. `losos.edgeGateway.jobs.images` lists the images a job may
run, and `losos.edgeGateway.jobs.memoryPerVcpu` caps the memory per vCPU at
2048 MiB unless you change it.

A box names itself to the Swarm. A dishonest one could claim another box's
name and attract its jobs, so it could read their commands and their output.
Rent for work you would show the seller.
