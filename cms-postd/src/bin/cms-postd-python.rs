// -*- coding: utf-8 -*-
//
// Simple CMS
//
// Copyright (C) 2011-2024 Michael Büsch <m@bues.ch>
//
// Licensed under the Apache License version 2.0
// or the MIT license, at your option.
// SPDX-License-Identifier: Apache-2.0 OR MIT

#![forbid(unsafe_code)]

#[path = "../limits.rs"]
mod limits;
#[path = "../runner/python_backend.rs"]
mod python_backend;
#[path = "../reply.rs"]
mod reply;
#[path = "../request.rs"]
mod request;

use anyhow::{self as ah, Context as _, format_err as err};
use clap::Parser;
use cms_socket::{CmsSocketConnSync, MsgSerde};
use cms_socket_post::Msg;
use limits::{PY_POST_BACKEND_CPUTIME_FACT, PY_POST_BACKEND_TIMEOUT};
use python_backend::PyRunnerBackend;
use request::Request;
use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
use std::{
    io::stdin,
    os::{fd::AsFd as _, unix::net::UnixStream},
    path::PathBuf,
};

#[derive(Parser)]
struct Opts {
    /// Path to the POST handler database directory.
    db_post_path: PathBuf,
}

fn set_worker_limits(limits: &[(Resource, u64)]) -> ah::Result<()> {
    for &(resource, maximum) in limits {
        let inherited = getrlimit(resource);
        let maximum = inherited
            .maximum
            .map_or(maximum, |limit| limit.min(maximum));
        let current = inherited
            .current
            .map_or(maximum, |limit| limit.min(maximum));
        setrlimit(
            resource,
            Rlimit {
                current: Some(current),
                maximum: Some(maximum),
            },
        )
        .with_context(|| format!("Set Python worker {resource:?} limit"))?;
    }
    Ok(())
}

fn main() -> ah::Result<()> {
    let opts = Opts::parse();

    let cpu_time_limit =
        (PY_POST_BACKEND_TIMEOUT.as_secs_f64() * PY_POST_BACKEND_CPUTIME_FACT).ceil() as u64;
    set_worker_limits(&[(Resource::Cpu, cpu_time_limit)])?;

    let fd = stdin().as_fd().try_clone_to_owned()?;
    let mut conn = CmsSocketConnSync::from_stream(UnixStream::from(fd));

    let Some(Msg::RunPostHandler {
        path,
        query,
        form_fields,
    }) = conn.recv_msg(Msg::try_msg_deserialize)?
    else {
        return Err(err!("Python worker received an invalid request"));
    };

    let request = Request {
        path: path.into_checked()?,
        query,
        form_fields,
    };
    let reply = PyRunnerBackend::new(&opts.db_post_path).execute(request)?;

    conn.send_msg(&Msg::PostHandlerResult {
        error: reply.error,
        body: reply.body,
        mime: reply.mime,
    })
}
