use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::errors::*;
use serenity::all::CreateCommand;
use std::future::Future;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surfaces {
    Both,
    SlashOnly,
    TextOnly,
}

impl Surfaces {
    pub fn slash(self) -> bool {
        self != Surfaces::TextOnly
    }

    pub fn text(self) -> bool {
        self != Surfaces::SlashOnly
    }

    pub fn include(self, surface: &Surface) -> bool {
        match surface {
            Surface::Slash => self.slash(),
            Surface::Text { .. } => self.text(),
        }
    }
}

pub trait Command: Send + Sync + 'static {
    type Args: Send + 'static;

    fn name(&self) -> &'static str;

    fn aliases(&self) -> &'static [&'static str] {
        &[]
    }

    fn surfaces(&self) -> Surfaces {
        Surfaces::Both
    }

    fn community(&self) -> bool {
        false
    }

    fn ephemeral(&self) -> bool {
        false
    }

    fn doc(&self, config: &Config) -> impl Future<Output = String> + Send;

    fn usages(&self) -> Vec<DescribedUsage> {
        Vec::new()
    }

    fn slash_definitions(
        &self,
        _config: &Config,
    ) -> impl Future<Output = Vec<CreateCommand>> + Send {
        async { Vec::new() }
    }

    fn community_definitions(
        &self,
        config: &Config,
    ) -> impl Future<Output = Vec<CreateCommand>> + Send {
        self.slash_definitions(config)
    }

    fn parse_text(&self, _args: &str) -> ModmailResult<Self::Args> {
        Err(invalid_command())
    }

    fn parse_slash(&self, _options: &SlashOptions) -> ModmailResult<Self::Args> {
        Err(invalid_command())
    }

    fn run(
        &self,
        args: Self::Args,
        invocation: &Invocation,
        config: &Config,
    ) -> impl Future<Output = ModmailResult<()>> + Send;
}

pub type ReadyCommand =
    Box<dyn for<'a> FnOnce(&'a Invocation, &'a Config) -> BoxFuture<'a, ModmailResult<()>> + Send>;

pub trait DynCommand: Send + Sync {
    fn name(&self) -> &'static str;
    fn aliases(&self) -> &'static [&'static str];
    fn surfaces(&self) -> Surfaces;
    fn community(&self) -> bool;
    fn ephemeral(&self) -> bool;
    fn doc<'a>(&'a self, config: &'a Config) -> BoxFuture<'a, String>;
    fn usages(&self) -> Vec<DescribedUsage>;
    fn slash_definitions<'a>(&'a self, config: &'a Config) -> BoxFuture<'a, Vec<CreateCommand>>;
    fn community_definitions<'a>(&'a self, config: &'a Config)
    -> BoxFuture<'a, Vec<CreateCommand>>;
    fn read_text(self: Arc<Self>, args: &str) -> ModmailResult<ReadyCommand>;
    fn read_slash(self: Arc<Self>, options: &SlashOptions) -> ModmailResult<ReadyCommand>;
}

impl<C: Command> DynCommand for C {
    fn name(&self) -> &'static str {
        Command::name(self)
    }

    fn aliases(&self) -> &'static [&'static str] {
        Command::aliases(self)
    }

    fn surfaces(&self) -> Surfaces {
        Command::surfaces(self)
    }

    fn community(&self) -> bool {
        Command::community(self)
    }

    fn ephemeral(&self) -> bool {
        Command::ephemeral(self)
    }

    fn doc<'a>(&'a self, config: &'a Config) -> BoxFuture<'a, String> {
        Box::pin(Command::doc(self, config))
    }

    fn usages(&self) -> Vec<DescribedUsage> {
        Command::usages(self)
    }

    fn slash_definitions<'a>(&'a self, config: &'a Config) -> BoxFuture<'a, Vec<CreateCommand>> {
        Box::pin(Command::slash_definitions(self, config))
    }

    fn community_definitions<'a>(
        &'a self,
        config: &'a Config,
    ) -> BoxFuture<'a, Vec<CreateCommand>> {
        Box::pin(Command::community_definitions(self, config))
    }

    fn read_text(self: Arc<Self>, args: &str) -> ModmailResult<ReadyCommand> {
        let args = self.parse_text(args)?;
        Ok(ready(self, args))
    }

    fn read_slash(self: Arc<Self>, options: &SlashOptions) -> ModmailResult<ReadyCommand> {
        let args = self.parse_slash(options)?;
        Ok(ready(self, args))
    }
}

fn ready<C: Command>(command: Arc<C>, args: C::Args) -> ReadyCommand {
    Box::new(move |invocation, config| {
        Box::pin(async move { command.run(args, invocation, config).await })
    })
}
