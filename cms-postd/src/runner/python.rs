// -*- coding: utf-8 -*-
//
// Simple CMS
//
// Copyright (C) 2011-2024 Michael Büsch <m@bues.ch>
//
// Licensed under the Apache License version 2.0
// or the MIT license, at your option.
// SPDX-License-Identifier: Apache-2.0 OR MIT

use crate::{limits::PY_POST_BACKEND_TIMEOUT, reply::Reply, request::Request, runner::Runner};
use anyhow::{self as ah, Context as _, format_err as err};
use cms_socket::{CmsSocketConn, MsgSerde};
use cms_socket_post::Msg;
use std::{
    env::current_exe,
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::Path,
    process::Stdio,
};
use tokio::{process::Command, time::timeout};

pub struct PyRunner<'a> {
    db_post_path: &'a Path,
}

impl<'a> PyRunner<'a> {
    pub fn new(db_post_path: &'a Path) -> Self {
        Self { db_post_path }
    }
}

impl Runner for PyRunner<'_> {
    async fn run(&mut self, request: Request) -> ah::Result<Reply> {
        let (parent, child) = UnixStream::pair().context("Create backend socket")?;
        let mut conn = CmsSocketConn::from_std_stream(parent)?;

        // cms-postd-python backend executable is in the same directory as the current executable
        let backend_path = current_exe()
            .context("Get executable path")?
            .with_file_name("cms-postd-python");
        let mut backend = Command::new(backend_path)
            .arg("--")
            .arg(self.db_post_path)
            .stdin(Stdio::from(OwnedFd::from(child)))
            .kill_on_drop(true)
            .spawn()
            .context("Start Python backend")?;

        let result = timeout(PY_POST_BACKEND_TIMEOUT, async {
            conn.send_msg(&Msg::RunPostHandler {
                path: request.path.downgrade(),
                query: request.query,
                form_fields: request.form_fields,
            })
            .await
            .context("Send request to Python backend")?;
            let reply = match conn
                .recv_msg(Msg::try_msg_deserialize)
                .await
                .context("Receive reply from Python backend")?
            {
                Some(Msg::PostHandlerResult { error, body, mime }) => Reply { error, body, mime },
                _ => return Err(err!("Python backend returned an invalid reply")),
            };
            let status = backend.wait().await.context("Wait for Python backend")?;
            if !status.success() {
                return Err(err!("Python backend exited with {status}"));
            }
            Ok(reply)
        })
        .await;
        match result {
            Ok(result) => result,
            Err(_) => {
                backend
                    .kill()
                    .await
                    .context("Kill timed-out Python backend")?;
                Err(err!(
                    "Python backend timed out after {PY_POST_BACKEND_TIMEOUT:?}"
                ))
            }
        }
    }
}

// vim: ts=4 sw=4 expandtab
