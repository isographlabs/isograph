import type { InfalliblePromise, nominal } from '@isograph/runtime';
import type { GraphQLFetch as GraphQLFetch__entity } from './plugins/graphql/fetch';
import type {
  DataId as AbortQueuedMigrationsPayload__entity,
  DataId as AbortRepositoryMigrationPayload__entity,
  DataId as AcceptEnterpriseAdministratorInvitationPayload__entity,
  DataId as AcceptEnterpriseMemberInvitationPayload__entity,
  DataId as AcceptTopicSuggestionPayload__entity,
  DataId as AccessUserNamespaceRepositoryPayload__entity,
  DataId as ActorConnection__entity,
  DataId as ActorEdge__entity,
  DataId as ActorLocation__entity,
  DataId as AddAssigneesToAssignablePayload__entity,
  DataId as AddBlockedByPayload__entity,
  DataId as AddCloseIssueReferencesPayload__entity,
  DataId as AddCommentPayload__entity,
  DataId as AddDiscussionCommentPayload__entity,
  DataId as AddDiscussionPollVotePayload__entity,
  DataId as AddEnterpriseOrganizationMemberPayload__entity,
  DataId as AddEnterpriseSupportEntitlementPayload__entity,
  DataId as AddLabelsToLabelablePayload__entity,
  DataId as AddProjectCardPayload__entity,
  DataId as AddProjectColumnPayload__entity,
  DataId as AddProjectV2DraftIssuePayload__entity,
  DataId as AddProjectV2ItemByIdPayload__entity,
  DataId as AddPullRequestCreationCapBypassUsersPayload__entity,
  DataId as AddPullRequestReviewCommentPayload__entity,
  DataId as AddPullRequestReviewPayload__entity,
  DataId as AddPullRequestReviewThreadPayload__entity,
  DataId as AddPullRequestReviewThreadReplyPayload__entity,
  DataId as AddReactionPayload__entity,
  DataId as AddRelatesToPayload__entity,
  DataId as AddStarPayload__entity,
  DataId as AddSubIssuePayload__entity,
  DataId as AddUpvotePayload__entity,
  DataId as AddVerifiableDomainPayload__entity,
  DataId as AnnouncementBanner__entity,
  DataId as ApplyPendingIssueSuggestionsPayload__entity,
  DataId as ApproveDeploymentsPayload__entity,
  DataId as ApproveVerifiableDomainPayload__entity,
  DataId as ArchiveProjectV2ItemPayload__entity,
  DataId as ArchivePullRequestPayload__entity,
  DataId as ArchiveRepositoryPayload__entity,
  DataId as AssigneeConnection__entity,
  DataId as AssigneeEdge__entity,
  DataId as AutoMergeRequest__entity,
  DataId as BlameRange__entity,
  DataId as Blame__entity,
  DataId as BranchNamePatternParameters__entity,
  DataId as BranchProtectionRuleConflictConnection__entity,
  DataId as BranchProtectionRuleConflictEdge__entity,
  DataId as BranchProtectionRuleConflict__entity,
  DataId as BranchProtectionRuleConnection__entity,
  DataId as BranchProtectionRuleEdge__entity,
  DataId as BypassForcePushAllowanceConnection__entity,
  DataId as BypassForcePushAllowanceEdge__entity,
  DataId as BypassPullRequestAllowanceConnection__entity,
  DataId as BypassPullRequestAllowanceEdge__entity,
  DataId as CVSS__entity,
  DataId as CWEConnection__entity,
  DataId as CWEEdge__entity,
  DataId as CancelEnterpriseAdminInvitationPayload__entity,
  DataId as CancelEnterpriseMemberInvitationPayload__entity,
  DataId as CancelSponsorshipPayload__entity,
  DataId as ChangeUserStatusPayload__entity,
  DataId as CheckAnnotationConnection__entity,
  DataId as CheckAnnotationEdge__entity,
  DataId as CheckAnnotationPosition__entity,
  DataId as CheckAnnotationSpan__entity,
  DataId as CheckAnnotation__entity,
  DataId as CheckRunConnection__entity,
  DataId as CheckRunEdge__entity,
  DataId as CheckRunStateCount__entity,
  DataId as CheckStepConnection__entity,
  DataId as CheckStepEdge__entity,
  DataId as CheckStep__entity,
  DataId as CheckSuiteConnection__entity,
  DataId as CheckSuiteEdge__entity,
  DataId as ClearLabelsFromLabelablePayload__entity,
  DataId as ClearProjectV2ItemFieldValuePayload__entity,
  DataId as CloneProjectPayload__entity,
  DataId as CloneTemplateRepositoryPayload__entity,
  DataId as CloseDiscussionPayload__entity,
  DataId as CloseIssuePayload__entity,
  DataId as ClosePullRequestPayload__entity,
  DataId as CodeCoverageParameters__entity,
  DataId as CodeQualityParameters__entity,
  DataId as CodeScanningParameters__entity,
  DataId as CodeScanningTool__entity,
  DataId as CommitAuthorEmailPatternParameters__entity,
  DataId as CommitCommentConnection__entity,
  DataId as CommitCommentEdge__entity,
  DataId as CommitConnection__entity,
  DataId as CommitContributionsByRepository__entity,
  DataId as CommitEdge__entity,
  DataId as CommitHistoryConnection__entity,
  DataId as CommitMessagePatternParameters__entity,
  DataId as CommitterEmailPatternParameters__entity,
  DataId as ComparisonCommitConnection__entity,
  DataId as ContentWarning__entity,
  DataId as ContributingGuidelines__entity,
  DataId as ContributionCalendarDay__entity,
  DataId as ContributionCalendarMonth__entity,
  DataId as ContributionCalendarWeek__entity,
  DataId as ContributionCalendar__entity,
  DataId as ContributionsCollection__entity,
  DataId as ConvertProjectCardNoteToIssuePayload__entity,
  DataId as ConvertProjectV2DraftIssueItemToIssuePayload__entity,
  DataId as ConvertPullRequestToDraftPayload__entity,
  DataId as CopilotCodeReviewParameters__entity,
  DataId as CopilotCodeReviewSource__entity,
  DataId as CopilotEndpoints__entity,
  DataId as CopyProjectV2Payload__entity,
  DataId as CreateAttributionInvitationPayload__entity,
  DataId as CreateBranchProtectionRulePayload__entity,
  DataId as CreateCheckRunPayload__entity,
  DataId as CreateCheckSuitePayload__entity,
  DataId as CreateCommitOnBranchPayload__entity,
  DataId as CreateDeploymentPayload__entity,
  DataId as CreateDeploymentStatusPayload__entity,
  DataId as CreateDiscussionPayload__entity,
  DataId as CreateEnterpriseOrganizationPayload__entity,
  DataId as CreateEnvironmentPayload__entity,
  DataId as CreateIpAllowListEntryPayload__entity,
  DataId as CreateIssueFieldPayload__entity,
  DataId as CreateIssueFieldValuePayload__entity,
  DataId as CreateIssuePayload__entity,
  DataId as CreateIssueTypePayload__entity,
  DataId as CreateLabelPayload__entity,
  DataId as CreateLinkedBranchPayload__entity,
  DataId as CreateMigrationSourcePayload__entity,
  DataId as CreateProjectPayload__entity,
  DataId as CreateProjectV2FieldPayload__entity,
  DataId as CreateProjectV2IssueFieldPayload__entity,
  DataId as CreateProjectV2Payload__entity,
  DataId as CreateProjectV2StatusUpdatePayload__entity,
  DataId as CreateProjectV2ViewPayload__entity,
  DataId as CreatePullRequestPayload__entity,
  DataId as CreateRefPayload__entity,
  DataId as CreateRepositoryCustomPropertyPayload__entity,
  DataId as CreateRepositoryPayload__entity,
  DataId as CreateRepositoryRulesetPayload__entity,
  DataId as CreateSponsorsListingPayload__entity,
  DataId as CreateSponsorsTierPayload__entity,
  DataId as CreateSponsorshipPayload__entity,
  DataId as CreateSponsorshipsPayload__entity,
  DataId as CreateUserListPayload__entity,
  DataId as CreatedCommitContributionConnection__entity,
  DataId as CreatedCommitContributionEdge__entity,
  DataId as CreatedCommitContribution__entity,
  DataId as CreatedIssueContributionConnection__entity,
  DataId as CreatedIssueContributionEdge__entity,
  DataId as CreatedIssueContribution__entity,
  DataId as CreatedPullRequestContributionConnection__entity,
  DataId as CreatedPullRequestContributionEdge__entity,
  DataId as CreatedPullRequestContribution__entity,
  DataId as CreatedPullRequestReviewContributionConnection__entity,
  DataId as CreatedPullRequestReviewContributionEdge__entity,
  DataId as CreatedPullRequestReviewContribution__entity,
  DataId as CreatedRepositoryContributionConnection__entity,
  DataId as CreatedRepositoryContributionEdge__entity,
  DataId as CreatedRepositoryContribution__entity,
  DataId as CvssSeverities__entity,
  DataId as DeclineTopicSuggestionPayload__entity,
  DataId as DeleteBranchProtectionRulePayload__entity,
  DataId as DeleteDeploymentPayload__entity,
  DataId as DeleteDiscussionCommentPayload__entity,
  DataId as DeleteDiscussionPayload__entity,
  DataId as DeleteEnvironmentPayload__entity,
  DataId as DeleteIpAllowListEntryPayload__entity,
  DataId as DeleteIssueCommentPayload__entity,
  DataId as DeleteIssueFieldPayload__entity,
  DataId as DeleteIssueFieldValuePayload__entity,
  DataId as DeleteIssuePayload__entity,
  DataId as DeleteIssueTypePayload__entity,
  DataId as DeleteLabelPayload__entity,
  DataId as DeleteLinkedBranchPayload__entity,
  DataId as DeletePackageVersionPayload__entity,
  DataId as DeleteProjectCardPayload__entity,
  DataId as DeleteProjectColumnPayload__entity,
  DataId as DeleteProjectPayload__entity,
  DataId as DeleteProjectV2FieldPayload__entity,
  DataId as DeleteProjectV2ItemPayload__entity,
  DataId as DeleteProjectV2Payload__entity,
  DataId as DeleteProjectV2StatusUpdatePayload__entity,
  DataId as DeleteProjectV2ViewPayload__entity,
  DataId as DeleteProjectV2WorkflowPayload__entity,
  DataId as DeletePullRequestReviewCommentPayload__entity,
  DataId as DeletePullRequestReviewPayload__entity,
  DataId as DeleteRefPayload__entity,
  DataId as DeleteRepositoryCustomPropertyPayload__entity,
  DataId as DeleteRepositoryRulesetPayload__entity,
  DataId as DeleteUserListPayload__entity,
  DataId as DeleteVerifiableDomainPayload__entity,
  DataId as DependabotUpdateError__entity,
  DataId as DependabotUpdate__entity,
  DataId as DependencyGraphDependencyConnection__entity,
  DataId as DependencyGraphDependencyEdge__entity,
  DataId as DependencyGraphDependency__entity,
  DataId as DependencyGraphManifestConnection__entity,
  DataId as DependencyGraphManifestEdge__entity,
  DataId as DeployKeyConnection__entity,
  DataId as DeployKeyEdge__entity,
  DataId as DeploymentConnection__entity,
  DataId as DeploymentEdge__entity,
  DataId as DeploymentProtectionRuleConnection__entity,
  DataId as DeploymentProtectionRuleEdge__entity,
  DataId as DeploymentProtectionRule__entity,
  DataId as DeploymentRequestConnection__entity,
  DataId as DeploymentRequestEdge__entity,
  DataId as DeploymentRequest__entity,
  DataId as DeploymentReviewConnection__entity,
  DataId as DeploymentReviewEdge__entity,
  DataId as DeploymentReviewerConnection__entity,
  DataId as DeploymentReviewerEdge__entity,
  DataId as DeploymentStatusConnection__entity,
  DataId as DeploymentStatusEdge__entity,
  DataId as DequeuePullRequestPayload__entity,
  DataId as DisablePullRequestAutoMergePayload__entity,
  DataId as DiscussionCategoryConnection__entity,
  DataId as DiscussionCategoryEdge__entity,
  DataId as DiscussionCommentConnection__entity,
  DataId as DiscussionCommentEdge__entity,
  DataId as DiscussionConnection__entity,
  DataId as DiscussionEdge__entity,
  DataId as DiscussionPollOptionConnection__entity,
  DataId as DiscussionPollOptionEdge__entity,
  DataId as DismissPullRequestReviewPayload__entity,
  DataId as DismissRepositoryVulnerabilityAlertPayload__entity,
  DataId as DismissalRestriction__entity,
  DataId as EPSS__entity,
  DataId as EnablePullRequestAutoMergePayload__entity,
  DataId as EnqueuePullRequestPayload__entity,
  DataId as EnterpriseAdministratorConnection__entity,
  DataId as EnterpriseAdministratorEdge__entity,
  DataId as EnterpriseAdministratorInvitationConnection__entity,
  DataId as EnterpriseAdministratorInvitationEdge__entity,
  DataId as EnterpriseBillingInfo__entity,
  DataId as EnterpriseConnection__entity,
  DataId as EnterpriseCopilotCodeReviewPolicy__entity,
  DataId as EnterpriseEdge__entity,
  DataId as EnterpriseFailedInvitationConnection__entity,
  DataId as EnterpriseFailedInvitationEdge__entity,
  DataId as EnterpriseMemberConnection__entity,
  DataId as EnterpriseMemberEdge__entity,
  DataId as EnterpriseMemberInvitationConnection__entity,
  DataId as EnterpriseMemberInvitationEdge__entity,
  DataId as EnterpriseOrganizationMembershipConnection__entity,
  DataId as EnterpriseOrganizationMembershipEdge__entity,
  DataId as EnterpriseOutsideCollaboratorConnection__entity,
  DataId as EnterpriseOutsideCollaboratorEdge__entity,
  DataId as EnterpriseOwnerInfo__entity,
  DataId as EnterprisePendingMemberInvitationConnection__entity,
  DataId as EnterprisePendingMemberInvitationEdge__entity,
  DataId as EnterpriseRepositoryInfoConnection__entity,
  DataId as EnterpriseRepositoryInfoEdge__entity,
  DataId as EnterpriseServerInstallationConnection__entity,
  DataId as EnterpriseServerInstallationEdge__entity,
  DataId as EnterpriseServerInstallationMembershipConnection__entity,
  DataId as EnterpriseServerInstallationMembershipEdge__entity,
  DataId as EnterpriseServerUserAccountConnection__entity,
  DataId as EnterpriseServerUserAccountEdge__entity,
  DataId as EnterpriseServerUserAccountEmailConnection__entity,
  DataId as EnterpriseServerUserAccountEmailEdge__entity,
  DataId as EnterpriseServerUserAccountsUploadConnection__entity,
  DataId as EnterpriseServerUserAccountsUploadEdge__entity,
  DataId as EnterpriseTeamAssignedOrganizationConnection__entity,
  DataId as EnterpriseTeamAssignedOrganizationEdge__entity,
  DataId as EnterpriseTeamConnection__entity,
  DataId as EnterpriseTeamEdge__entity,
  DataId as EnterpriseTeamMemberConnection__entity,
  DataId as EnterpriseTeamMemberEdge__entity,
  DataId as EnvironmentConnection__entity,
  DataId as EnvironmentEdge__entity,
  DataId as ExternalIdentityAttribute__entity,
  DataId as ExternalIdentityConnection__entity,
  DataId as ExternalIdentityEdge__entity,
  DataId as ExternalIdentitySamlAttributes__entity,
  DataId as ExternalIdentityScimAttributes__entity,
  DataId as FileExtensionRestrictionParameters__entity,
  DataId as FilePathRestrictionParameters__entity,
  DataId as FollowOrganizationPayload__entity,
  DataId as FollowUserPayload__entity,
  DataId as FollowerConnection__entity,
  DataId as FollowingConnection__entity,
  DataId as FundingLink__entity,
  DataId as GenericHovercardContext__entity,
  DataId as GistCommentConnection__entity,
  DataId as GistCommentEdge__entity,
  DataId as GistConnection__entity,
  DataId as GistEdge__entity,
  DataId as GistFile__entity,
  DataId as GitActorConnection__entity,
  DataId as GitActorEdge__entity,
  DataId as GitActor__entity,
  DataId as GitHubMetadata__entity,
  DataId as GpgSignature__entity,
  DataId as GrantEnterpriseOrganizationsMigratorRolePayload__entity,
  DataId as GrantMigratorRolePayload__entity,
  GraphQLStore as GraphQLStore__entity,
  DataId as Hovercard__entity,
  DataId as ImportProjectPayload__entity,
  DataId as InviteEnterpriseAdminPayload__entity,
  DataId as InviteEnterpriseMemberPayload__entity,
  DataId as IpAllowListEntryConnection__entity,
  DataId as IpAllowListEntryEdge__entity,
  DataId as IssueCommentConnection__entity,
  DataId as IssueCommentEdge__entity,
  DataId as IssueConnection__entity,
  DataId as IssueContributionsByRepository__entity,
  DataId as IssueDependenciesSummary__entity,
  DataId as IssueEdge__entity,
  DataId as IssueFieldTimelineOption__entity,
  DataId as IssueFieldValueConnection__entity,
  DataId as IssueFieldValueEdge__entity,
  DataId as IssueFieldsConnection__entity,
  DataId as IssueFieldsEdge__entity,
  DataId as IssueTemplate__entity,
  DataId as IssueTimelineConnection__entity,
  DataId as IssueTimelineItemEdge__entity,
  DataId as IssueTimelineItemsConnection__entity,
  DataId as IssueTimelineItemsEdge__entity,
  DataId as IssueTypeConnection__entity,
  DataId as IssueTypeEdge__entity,
  DataId as IssueUpdateIntent__entity,
  DataId as JoinedGitHubContribution__entity,
  DataId as LabelConnection__entity,
  DataId as LabelEdge__entity,
  DataId as LanguageConnection__entity,
  DataId as LanguageEdge__entity,
  DataId as LicenseRule__entity,
  DataId as LinkProjectV2ToRepositoryPayload__entity,
  DataId as LinkProjectV2ToTeamPayload__entity,
  DataId as LinkRepositoryToProjectPayload__entity,
  DataId as LinkedBranchConnection__entity,
  DataId as LinkedBranchEdge__entity,
  DataId as LockLockablePayload__entity,
  DataId as MannequinConnection__entity,
  DataId as MannequinEdge__entity,
  DataId as MarkDiscussionCommentAsAnswerPayload__entity,
  DataId as MarkFileAsViewedPayload__entity,
  DataId as MarkProjectV2AsTemplatePayload__entity,
  DataId as MarkPullRequestReadyForReviewPayload__entity,
  DataId as MarketplaceListingConnection__entity,
  DataId as MarketplaceListingEdge__entity,
  DataId as MaxFilePathLengthParameters__entity,
  DataId as MaxFileSizeParameters__entity,
  DataId as MergeBranchPayload__entity,
  DataId as MergePullRequestPayload__entity,
  DataId as MergeQueueConfiguration__entity,
  DataId as MergeQueueEntryConnection__entity,
  DataId as MergeQueueEntryEdge__entity,
  DataId as MergeQueueParameters__entity,
  DataId as MilestoneConnection__entity,
  DataId as MilestoneEdge__entity,
  DataId as MinimizeCommentPayload__entity,
  DataId as MoveProjectCardPayload__entity,
  DataId as MoveProjectColumnPayload__entity,
  DataId as Mutation__entity,
  DataId as OrgRestoreMemberMembershipOrganizationAuditEntryData__entity,
  DataId as OrgRestoreMemberMembershipRepositoryAuditEntryData__entity,
  DataId as OrgRestoreMemberMembershipTeamAuditEntryData__entity,
  DataId as OrganizationAuditEntryConnection__entity,
  DataId as OrganizationAuditEntryEdge__entity,
  DataId as OrganizationConnection__entity,
  DataId as OrganizationCopilotCodeReviewDefaultEffort__entity,
  DataId as OrganizationCopilotCodeReviewPolicy__entity,
  DataId as OrganizationCopilotCodeReviewRunnerConfiguration__entity,
  DataId as OrganizationCopilotCodeReviewSettings__entity,
  DataId as OrganizationEdge__entity,
  DataId as OrganizationEnterpriseOwnerConnection__entity,
  DataId as OrganizationEnterpriseOwnerEdge__entity,
  DataId as OrganizationInvitationConnection__entity,
  DataId as OrganizationInvitationEdge__entity,
  DataId as OrganizationMemberConnection__entity,
  DataId as OrganizationMemberEdge__entity,
  DataId as OrganizationPropertyConditionTarget__entity,
  DataId as OrganizationPropertyTargetDefinition__entity,
  DataId as OrganizationTeamsHovercardContext__entity,
  DataId as OrganizationsHovercardContext__entity,
  DataId as PackageConnection__entity,
  DataId as PackageEdge__entity,
  DataId as PackageFileConnection__entity,
  DataId as PackageFileEdge__entity,
  DataId as PackageStatistics__entity,
  DataId as PackageVersionConnection__entity,
  DataId as PackageVersionEdge__entity,
  DataId as PackageVersionStatistics__entity,
  DataId as PageInfo__entity,
  DataId as PermissionSource__entity,
  DataId as PinEnvironmentPayload__entity,
  DataId as PinIssueCommentPayload__entity,
  DataId as PinIssuePayload__entity,
  DataId as PinnableItemConnection__entity,
  DataId as PinnableItemEdge__entity,
  DataId as PinnedDiscussionConnection__entity,
  DataId as PinnedDiscussionEdge__entity,
  DataId as PinnedEnvironmentConnection__entity,
  DataId as PinnedEnvironmentEdge__entity,
  DataId as PinnedIssueConnection__entity,
  DataId as PinnedIssueEdge__entity,
  DataId as PlanningStatusCategory__entity,
  DataId as PlanningStatusConnection__entity,
  DataId as PlanningStatusEdge__entity,
  DataId as ProfileItemShowcase__entity,
  DataId as ProjectCardConnection__entity,
  DataId as ProjectCardEdge__entity,
  DataId as ProjectColumnConnection__entity,
  DataId as ProjectColumnEdge__entity,
  DataId as ProjectConnection__entity,
  DataId as ProjectEdge__entity,
  DataId as ProjectProgress__entity,
  DataId as ProjectV2ActorConnection__entity,
  DataId as ProjectV2ActorEdge__entity,
  DataId as ProjectV2Connection__entity,
  DataId as ProjectV2Edge__entity,
  DataId as ProjectV2FieldConfigurationConnection__entity,
  DataId as ProjectV2FieldConfigurationEdge__entity,
  DataId as ProjectV2FieldConnection__entity,
  DataId as ProjectV2FieldEdge__entity,
  DataId as ProjectV2ItemConnection__entity,
  DataId as ProjectV2ItemEdge__entity,
  DataId as ProjectV2ItemFieldLabelValue__entity,
  DataId as ProjectV2ItemFieldMilestoneValue__entity,
  DataId as ProjectV2ItemFieldPullRequestValue__entity,
  DataId as ProjectV2ItemFieldRepositoryValue__entity,
  DataId as ProjectV2ItemFieldReviewerValue__entity,
  DataId as ProjectV2ItemFieldUserValue__entity,
  DataId as ProjectV2ItemFieldValueConnection__entity,
  DataId as ProjectV2ItemFieldValueEdge__entity,
  DataId as ProjectV2ItemIssueFieldValue__entity,
  DataId as ProjectV2IterationFieldConfiguration__entity,
  DataId as ProjectV2IterationFieldIteration__entity,
  DataId as ProjectV2MultiSelectFieldOption__entity,
  DataId as ProjectV2SingleSelectFieldOption__entity,
  DataId as ProjectV2SortByConnection__entity,
  DataId as ProjectV2SortByEdge__entity,
  DataId as ProjectV2SortByFieldConnection__entity,
  DataId as ProjectV2SortByFieldEdge__entity,
  DataId as ProjectV2SortByField__entity,
  DataId as ProjectV2SortBy__entity,
  DataId as ProjectV2StatusUpdateConnection__entity,
  DataId as ProjectV2StatusUpdateEdge__entity,
  DataId as ProjectV2ViewConfiguration__entity,
  DataId as ProjectV2ViewConnection__entity,
  DataId as ProjectV2ViewEdge__entity,
  DataId as ProjectV2WorkflowConnection__entity,
  DataId as ProjectV2WorkflowEdge__entity,
  DataId as PromoteRepositoryCustomPropertyPayload__entity,
  DataId as PropertyTargetDefinition__entity,
  DataId as PublicKeyConnection__entity,
  DataId as PublicKeyEdge__entity,
  DataId as PublishSponsorsTierPayload__entity,
  DataId as PullRequestChangedFileConnection__entity,
  DataId as PullRequestChangedFileEdge__entity,
  DataId as PullRequestChangedFile__entity,
  DataId as PullRequestCommitConnection__entity,
  DataId as PullRequestCommitEdge__entity,
  DataId as PullRequestConnection__entity,
  DataId as PullRequestContributionsByRepository__entity,
  DataId as PullRequestCreationCapConfig__entity,
  DataId as PullRequestEdge__entity,
  DataId as PullRequestParameters__entity,
  DataId as PullRequestReviewCommentConnection__entity,
  DataId as PullRequestReviewCommentEdge__entity,
  DataId as PullRequestReviewConnection__entity,
  DataId as PullRequestReviewContributionsByRepository__entity,
  DataId as PullRequestReviewEdge__entity,
  DataId as PullRequestReviewThreadConnection__entity,
  DataId as PullRequestReviewThreadEdge__entity,
  DataId as PullRequestRevisionMarker__entity,
  DataId as PullRequestStackEntryConnection__entity,
  DataId as PullRequestStackEntryEdge__entity,
  DataId as PullRequestTemplate__entity,
  DataId as PullRequestTimelineConnection__entity,
  DataId as PullRequestTimelineItemEdge__entity,
  DataId as PullRequestTimelineItemsConnection__entity,
  DataId as PullRequestTimelineItemsEdge__entity,
  DataId as PushAllowanceConnection__entity,
  DataId as PushAllowanceEdge__entity,
  DataId as RateLimit__entity,
  DataId as ReactingUserConnection__entity,
  DataId as ReactingUserEdge__entity,
  DataId as ReactionConnection__entity,
  DataId as ReactionEdge__entity,
  DataId as ReactionGroup__entity,
  DataId as ReactorConnection__entity,
  DataId as ReactorEdge__entity,
  DataId as RefConnection__entity,
  DataId as RefEdge__entity,
  DataId as RefNameConditionTarget__entity,
  DataId as RefUpdateRule__entity,
  DataId as RegenerateEnterpriseIdentityProviderRecoveryCodesPayload__entity,
  DataId as RegenerateVerifiableDomainTokenPayload__entity,
  DataId as RejectDeploymentsPayload__entity,
  DataId as RejectPendingIssueSuggestionsPayload__entity,
  DataId as ReleaseAssetConnection__entity,
  DataId as ReleaseAssetEdge__entity,
  DataId as ReleaseConnection__entity,
  DataId as ReleaseEdge__entity,
  DataId as RemoveAssigneesFromAssignablePayload__entity,
  DataId as RemoveBlockedByPayload__entity,
  DataId as RemoveCloseIssueReferencesPayload__entity,
  DataId as RemoveEnterpriseAdminPayload__entity,
  DataId as RemoveEnterpriseIdentityProviderPayload__entity,
  DataId as RemoveEnterpriseMemberPayload__entity,
  DataId as RemoveEnterpriseOrganizationPayload__entity,
  DataId as RemoveEnterpriseSupportEntitlementPayload__entity,
  DataId as RemoveLabelsFromLabelablePayload__entity,
  DataId as RemoveOutsideCollaboratorPayload__entity,
  DataId as RemovePullRequestCreationCapBypassUsersPayload__entity,
  DataId as RemoveReactionPayload__entity,
  DataId as RemoveRelatesToPayload__entity,
  DataId as RemoveStarPayload__entity,
  DataId as RemoveSubIssuePayload__entity,
  DataId as RemoveUpvotePayload__entity,
  DataId as ReopenDiscussionPayload__entity,
  DataId as ReopenIssuePayload__entity,
  DataId as ReopenPullRequestPayload__entity,
  DataId as ReorderEnvironmentPayload__entity,
  DataId as ReplaceActorsForAssignablePayload__entity,
  DataId as RepositoryCodeownersError__entity,
  DataId as RepositoryCodeowners__entity,
  DataId as RepositoryCollaboratorConnection__entity,
  DataId as RepositoryCollaboratorEdge__entity,
  DataId as RepositoryConnection__entity,
  DataId as RepositoryContactLink__entity,
  DataId as RepositoryCopilotCodeReviewEffort__entity,
  DataId as RepositoryCopilotCodeReviewSettings__entity,
  DataId as RepositoryCustomPropertyConnection__entity,
  DataId as RepositoryCustomPropertyEdge__entity,
  DataId as RepositoryCustomPropertyValueConnection__entity,
  DataId as RepositoryCustomPropertyValueEdge__entity,
  DataId as RepositoryCustomPropertyValue__entity,
  DataId as RepositoryEdge__entity,
  DataId as RepositoryIdConditionTarget__entity,
  DataId as RepositoryInteractionAbility__entity,
  DataId as RepositoryInvitationConnection__entity,
  DataId as RepositoryInvitationEdge__entity,
  DataId as RepositoryMigrationConnection__entity,
  DataId as RepositoryMigrationEdge__entity,
  DataId as RepositoryNameConditionTarget__entity,
  DataId as RepositoryPlanFeatures__entity,
  DataId as RepositoryPropertyConditionTarget__entity,
  DataId as RepositoryRuleConditions__entity,
  DataId as RepositoryRuleConnection__entity,
  DataId as RepositoryRuleEdge__entity,
  DataId as RepositoryRulesetBypassActorConnection__entity,
  DataId as RepositoryRulesetBypassActorEdge__entity,
  DataId as RepositoryRulesetConnection__entity,
  DataId as RepositoryRulesetEdge__entity,
  DataId as RepositoryTopicConnection__entity,
  DataId as RepositoryTopicEdge__entity,
  DataId as RepositoryVulnerabilityAlertConnection__entity,
  DataId as RepositoryVulnerabilityAlertEdge__entity,
  DataId as ReprioritizeSubIssuePayload__entity,
  DataId as RequestCopilotCodeReviewPayload__entity,
  DataId as RequestReviewsByLoginPayload__entity,
  DataId as RequestReviewsPayload__entity,
  DataId as RequestedReviewerConnection__entity,
  DataId as RequestedReviewerEdge__entity,
  DataId as RequiredDeploymentsParameters__entity,
  DataId as RequiredReviewerConfiguration__entity,
  DataId as RequiredStatusCheckDescription__entity,
  DataId as RequiredStatusChecksParameters__entity,
  DataId as RerequestCheckSuitePayload__entity,
  DataId as RerequestReviewsPayload__entity,
  DataId as ResolveReviewThreadPayload__entity,
  DataId as RestrictedContribution__entity,
  DataId as RetireSponsorsTierPayload__entity,
  DataId as RevertPullRequestPayload__entity,
  DataId as ReviewDismissalAllowanceConnection__entity,
  DataId as ReviewDismissalAllowanceEdge__entity,
  DataId as ReviewRequestConnection__entity,
  DataId as ReviewRequestEdge__entity,
  DataId as ReviewStatusHovercardContext__entity,
  DataId as RevokeEnterpriseOrganizationsMigratorRolePayload__entity,
  DataId as RevokeMigratorRolePayload__entity,
  DataId as SavedReplyConnection__entity,
  DataId as SavedReplyEdge__entity,
  DataId as SearchResultItemConnection__entity,
  DataId as SearchResultItemEdge__entity,
  DataId as SecurityAdvisoryConnection__entity,
  DataId as SecurityAdvisoryEdge__entity,
  DataId as SecurityAdvisoryIdentifier__entity,
  DataId as SecurityAdvisoryPackageVersion__entity,
  DataId as SecurityAdvisoryPackage__entity,
  DataId as SecurityAdvisoryReference__entity,
  DataId as SecurityVulnerabilityConnection__entity,
  DataId as SecurityVulnerabilityEdge__entity,
  DataId as SecurityVulnerability__entity,
  DataId as SetEnterpriseIdentityProviderPayload__entity,
  DataId as SetIssueFieldValuePayload__entity,
  DataId as SetIssueStatusPayload__entity,
  DataId as SetOrganizationInteractionLimitPayload__entity,
  DataId as SetRepositoryCustomPropertyValuesPayload__entity,
  DataId as SetRepositoryInteractionLimitPayload__entity,
  DataId as SetUserInteractionLimitPayload__entity,
  DataId as SmimeSignature__entity,
  DataId as SocialAccountConnection__entity,
  DataId as SocialAccountEdge__entity,
  DataId as SocialAccount__entity,
  DataId as SponsorAndLifetimeValueConnection__entity,
  DataId as SponsorAndLifetimeValueEdge__entity,
  DataId as SponsorAndLifetimeValue__entity,
  DataId as SponsorConnection__entity,
  DataId as SponsorEdge__entity,
  DataId as SponsorableItemConnection__entity,
  DataId as SponsorableItemEdge__entity,
  DataId as SponsorsActivityConnection__entity,
  DataId as SponsorsActivityEdge__entity,
  DataId as SponsorsGoal__entity,
  DataId as SponsorsTierAdminInfo__entity,
  DataId as SponsorsTierConnection__entity,
  DataId as SponsorsTierEdge__entity,
  DataId as SponsorshipConnection__entity,
  DataId as SponsorshipEdge__entity,
  DataId as SponsorshipNewsletterConnection__entity,
  DataId as SponsorshipNewsletterEdge__entity,
  DataId as SshSignature__entity,
  DataId as StargazerConnection__entity,
  DataId as StargazerEdge__entity,
  DataId as StarredRepositoryConnection__entity,
  DataId as StarredRepositoryEdge__entity,
  DataId as StartOrganizationMigrationPayload__entity,
  DataId as StartRepositoryMigrationPayload__entity,
  DataId as StatusCheckConfiguration__entity,
  DataId as StatusCheckRollupContextConnection__entity,
  DataId as StatusCheckRollupContextEdge__entity,
  DataId as StatusContextStateCount__entity,
  DataId as StripeConnectAccount__entity,
  DataId as SubIssuesSummary__entity,
  DataId as SubmitPullRequestReviewPayload__entity,
  DataId as SubmoduleConnection__entity,
  DataId as SubmoduleEdge__entity,
  DataId as Submodule__entity,
  DataId as SuggestedReviewerActorConnection__entity,
  DataId as SuggestedReviewerActorEdge__entity,
  DataId as SuggestedReviewerActor__entity,
  DataId as SuggestedReviewer__entity,
  DataId as TagNamePatternParameters__entity,
  DataId as TeamConnection__entity,
  DataId as TeamEdge__entity,
  DataId as TeamMemberConnection__entity,
  DataId as TeamMemberEdge__entity,
  DataId as TeamRepositoryConnection__entity,
  DataId as TeamRepositoryEdge__entity,
  DataId as TextMatchHighlight__entity,
  DataId as TextMatch__entity,
  DataId as TransferEnterpriseOrganizationPayload__entity,
  DataId as TransferIssuePayload__entity,
  DataId as TreeEntry__entity,
  DataId as UnarchiveProjectV2ItemPayload__entity,
  DataId as UnarchivePullRequestPayload__entity,
  DataId as UnarchiveRepositoryPayload__entity,
  DataId as UnfollowOrganizationPayload__entity,
  DataId as UnfollowUserPayload__entity,
  DataId as UnknownSignature__entity,
  DataId as UnlinkProjectV2FromRepositoryPayload__entity,
  DataId as UnlinkProjectV2FromTeamPayload__entity,
  DataId as UnlinkRepositoryFromProjectPayload__entity,
  DataId as UnlockLockablePayload__entity,
  DataId as UnmarkDiscussionCommentAsAnswerPayload__entity,
  DataId as UnmarkFileAsViewedPayload__entity,
  DataId as UnmarkIssueAsDuplicatePayload__entity,
  DataId as UnmarkProjectV2AsTemplatePayload__entity,
  DataId as UnminimizeCommentPayload__entity,
  DataId as UnpinIssueCommentPayload__entity,
  DataId as UnpinIssuePayload__entity,
  DataId as UnresolveReviewThreadPayload__entity,
  DataId as UpdateBranchProtectionRulePayload__entity,
  DataId as UpdateCheckRunPayload__entity,
  DataId as UpdateCheckSuitePreferencesPayload__entity,
  DataId as UpdateDiscussionCommentPayload__entity,
  DataId as UpdateDiscussionPayload__entity,
  DataId as UpdateEnterpriseAdministratorRolePayload__entity,
  DataId as UpdateEnterpriseAllowPrivateRepositoryForkingSettingPayload__entity,
  DataId as UpdateEnterpriseCopilotCodeReviewPolicyPayload__entity,
  DataId as UpdateEnterpriseDefaultRepositoryPermissionSettingPayload__entity,
  DataId as UpdateEnterpriseDeployKeySettingPayload__entity,
  DataId
    as UpdateEnterpriseMembersCanChangeRepositoryVisibilitySettingPayload__entity,
  DataId as UpdateEnterpriseMembersCanCreateRepositoriesSettingPayload__entity,
  DataId as UpdateEnterpriseMembersCanDeleteIssuesSettingPayload__entity,
  DataId as UpdateEnterpriseMembersCanDeleteRepositoriesSettingPayload__entity,
  DataId as UpdateEnterpriseMembersCanInviteCollaboratorsSettingPayload__entity,
  DataId as UpdateEnterpriseMembersCanMakePurchasesSettingPayload__entity,
  DataId
    as UpdateEnterpriseMembersCanUpdateProtectedBranchesSettingPayload__entity,
  DataId
    as UpdateEnterpriseMembersCanViewDependencyInsightsSettingPayload__entity,
  DataId as UpdateEnterpriseOrganizationProjectsSettingPayload__entity,
  DataId as UpdateEnterpriseOwnerOrganizationRolePayload__entity,
  DataId as UpdateEnterpriseProfilePayload__entity,
  DataId as UpdateEnterpriseRepositoryProjectsSettingPayload__entity,
  DataId
    as UpdateEnterpriseTwoFactorAuthenticationDisallowedMethodsSettingPayload__entity,
  DataId
    as UpdateEnterpriseTwoFactorAuthenticationRequiredSettingPayload__entity,
  DataId as UpdateEnvironmentPayload__entity,
  DataId as UpdateIpAllowListEnabledSettingPayload__entity,
  DataId as UpdateIpAllowListEntryPayload__entity,
  DataId as UpdateIpAllowListForInstalledAppsEnabledSettingPayload__entity,
  DataId as UpdateIpAllowListUserLevelEnforcementEnabledSettingPayload__entity,
  DataId as UpdateIssueCommentPayload__entity,
  DataId as UpdateIssueFieldPayload__entity,
  DataId as UpdateIssueFieldValuePayload__entity,
  DataId as UpdateIssueIssueTypePayload__entity,
  DataId as UpdateIssuePayload__entity,
  DataId as UpdateIssueTypePayload__entity,
  DataId as UpdateLabelPayload__entity,
  DataId as UpdateNotificationRestrictionSettingPayload__entity,
  DataId
    as UpdateOrganizationAllowPrivateRepositoryForkingSettingPayload__entity,
  DataId as UpdateOrganizationCopilotCodeReviewPolicyPayload__entity,
  DataId
    as UpdateOrganizationCopilotCodeReviewRunnerConfigurationPayload__entity,
  DataId as UpdateOrganizationCopilotCodeReviewSettingsPayload__entity,
  DataId as UpdateOrganizationWebCommitSignoffSettingPayload__entity,
  DataId as UpdateParameters__entity,
  DataId as UpdatePatreonSponsorabilityPayload__entity,
  DataId as UpdateProjectCardPayload__entity,
  DataId as UpdateProjectColumnPayload__entity,
  DataId as UpdateProjectPayload__entity,
  DataId as UpdateProjectV2CollaboratorsPayload__entity,
  DataId as UpdateProjectV2DraftIssuePayload__entity,
  DataId as UpdateProjectV2FieldPayload__entity,
  DataId as UpdateProjectV2ItemFieldValuePayload__entity,
  DataId as UpdateProjectV2ItemPositionPayload__entity,
  DataId as UpdateProjectV2Payload__entity,
  DataId as UpdateProjectV2StatusUpdatePayload__entity,
  DataId as UpdateProjectV2ViewPayload__entity,
  DataId as UpdatePullRequestBranchPayload__entity,
  DataId as UpdatePullRequestPayload__entity,
  DataId as UpdatePullRequestReviewCommentPayload__entity,
  DataId as UpdatePullRequestReviewPayload__entity,
  DataId as UpdateRefPayload__entity,
  DataId as UpdateRefsPayload__entity,
  DataId as UpdateRepositoryCopilotCodeReviewSettingsPayload__entity,
  DataId as UpdateRepositoryCustomPropertyPayload__entity,
  DataId as UpdateRepositoryPayload__entity,
  DataId as UpdateRepositoryRulesetPayload__entity,
  DataId as UpdateRepositoryWebCommitSignoffSettingPayload__entity,
  DataId as UpdateSponsorshipPreferencesPayload__entity,
  DataId as UpdateSubscriptionPayload__entity,
  DataId as UpdateTeamReviewAssignmentPayload__entity,
  DataId as UpdateTeamsRepositoryPayload__entity,
  DataId as UpdateTopicsPayload__entity,
  DataId as UpdateUserListPayload__entity,
  DataId as UpdateUserListsForItemPayload__entity,
  DataId as UserConnection__entity,
  DataId as UserContentEditConnection__entity,
  DataId as UserContentEditEdge__entity,
  DataId as UserEdge__entity,
  DataId as UserEmailMetadata__entity,
  DataId as UserListConnection__entity,
  DataId as UserListEdge__entity,
  DataId as UserListItemsConnection__entity,
  DataId as UserListItemsEdge__entity,
  DataId as UserListSuggestion__entity,
  DataId as UserNamespaceRepositoryConnection__entity,
  DataId as UserNamespaceRepositoryEdge__entity,
  DataId as UserStatusConnection__entity,
  DataId as UserStatusEdge__entity,
  DataId as VerifiableDomainConnection__entity,
  DataId as VerifiableDomainEdge__entity,
  DataId as VerifyVerifiableDomainPayload__entity,
  DataId as ViewerHovercardContext__entity,
  DataId as WorkflowFileReference__entity,
  DataId as WorkflowRunConnection__entity,
  DataId as WorkflowRunEdge__entity,
  DataId as WorkflowsParameters__entity,
} from './plugins/graphql/store';

type Type0__Option = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the invitation being accepted */
  readonly invitationId: string;
};
type Type1__Option = Option<ReadonlyArray<string>>;
type Type2__AssigneeUpdateInput = Option<ReadonlyArray<AssigneeUpdateInput>>;
type Type3__LabelUpdateInput = Option<ReadonlyArray<LabelUpdateInput>>;
type Type4__Option = {
  /** How this rule appears when configuring it. */
  readonly name: Option<string>;
  /** If true, the rule will fail if the pattern matches. */
  readonly negate: Option<boolean>;
  /** The operator to use for matching. */
  readonly operator: string;
  /** The pattern to match with. */
  readonly pattern: string;
};
type Type5__RequiredStatusCheckInput = Option<
  ReadonlyArray<RequiredStatusCheckInput>
>;
type Type6__IssueFieldSingleSelectOptionInput = Option<
  ReadonlyArray<IssueFieldSingleSelectOptionInput>
>;
type Type7__Option = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the comment to delete. */
  readonly id: string;
};
type Type8__Option = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the field to delete. */
  readonly fieldId: string;
};
export type AbortQueuedMigrationsInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the organization that is running the migrations. */
  readonly ownerId: string;
} & {
  readonly [nominal]: readonly ['AbortQueuedMigrationsInput'];
};
export type AbortQueuedMigrationsPayload = AbortQueuedMigrationsPayload__entity;
export type AbortRepositoryMigrationInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the migration to be aborted. */
  readonly migrationId: string;
} & {
  readonly [nominal]: readonly ['AbortRepositoryMigrationInput'];
};
export type AbortRepositoryMigrationPayload =
  AbortRepositoryMigrationPayload__entity;
export type AcceptEnterpriseAdministratorInvitationInput = Type0__Option & {
  readonly [nominal]: readonly ['AcceptEnterpriseAdministratorInvitationInput'];
};
export type AcceptEnterpriseAdministratorInvitationPayload =
  AcceptEnterpriseAdministratorInvitationPayload__entity;
export type AcceptEnterpriseMemberInvitationInput = Type0__Option & {
  readonly [nominal]: readonly ['AcceptEnterpriseMemberInvitationInput'];
};
export type AcceptEnterpriseMemberInvitationPayload =
  AcceptEnterpriseMemberInvitationPayload__entity;
export type AcceptTopicSuggestionInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * The name of the suggested topic.
   *
   * **Upcoming Change on 2024-04-01 UTC**
   * **Description:** `name` will be removed.
   * **Reason:** Suggested topics are no longer supported
   */
  readonly name: Option<string>;
  /**
   * The Node ID of the repository.
   *
   * **Upcoming Change on 2024-04-01 UTC**
   * **Description:** `repositoryId` will be removed.
   * **Reason:** Suggested topics are no longer supported
   */
  readonly repositoryId: Option<string>;
} & {
  readonly [nominal]: readonly ['AcceptTopicSuggestionInput'];
};
export type AcceptTopicSuggestionPayload = AcceptTopicSuggestionPayload__entity;
export type AccessUserNamespaceRepositoryInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise owning the user namespace repository. */
  readonly enterpriseId: string;
  /** The ID of the user namespace repository to access. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['AccessUserNamespaceRepositoryInput'];
};
export type AccessUserNamespaceRepositoryPayload =
  AccessUserNamespaceRepositoryPayload__entity;
export type ActorConnection = ActorConnection__entity;
export type ActorEdge = ActorEdge__entity;
export type ActorLocation = ActorLocation__entity;
export type ActorType = {
  readonly kind: 'ActorType.TEAM';
  readonly value: null;
} | {
  readonly kind: 'ActorType.USER';
  readonly value: null;
};
export type AddAssigneesToAssignableInput = {
  /** Configuration for assigning Copilot to this issue. */
  readonly agentAssignment: Option<AgentAssignmentInput>;
  /** The id of the assignable object to add assignees to. */
  readonly assignableId: string;
  /** The ids of actors (users or bots) to add as assignees. Mutually exclusive with `assignees`. */
  readonly assigneeIds: Type1__Option;
  /**
   * An array of actors to add as assignees, each with optional rationale or
   * suggest flag. Mutually exclusive with `assigneeIds`.
   */
  readonly assignees: Type2__AssigneeUpdateInput;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
} & {
  readonly [nominal]: readonly ['AddAssigneesToAssignableInput'];
};
export type AddAssigneesToAssignablePayload =
  AddAssigneesToAssignablePayload__entity;
export type AddBlockedByInput = {
  /** The ID of the issue that blocks the given issue. */
  readonly blockingIssueId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue to be blocked. */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['AddBlockedByInput'];
};
export type AddBlockedByPayload = AddBlockedByPayload__entity;
export type AddCloseIssueReferencesInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the issue to add closing references to. */
  readonly issueId: string;
  /** IDs of the pull requests to link as closing references. Limit: 10. */
  readonly pullRequestIds: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['AddCloseIssueReferencesInput'];
};
export type AddCloseIssueReferencesPayload =
  AddCloseIssueReferencesPayload__entity;
export type AddCommentInput = {
  /** The contents of the comment. */
  readonly body: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the subject to modify. */
  readonly subjectId: string;
} & {
  readonly [nominal]: readonly ['AddCommentInput'];
};
export type AddCommentPayload = AddCommentPayload__entity;
export type AddDiscussionCommentInput = {
  /** The contents of the comment. */
  readonly body: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the discussion to comment on. */
  readonly discussionId: string;
  /** The Node ID of the discussion comment within this discussion to reply to. */
  readonly replyToId: Option<string>;
} & {
  readonly [nominal]: readonly ['AddDiscussionCommentInput'];
};
export type AddDiscussionCommentPayload = AddDiscussionCommentPayload__entity;
export type AddDiscussionPollVoteInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the discussion poll option to vote for. */
  readonly pollOptionId: string;
} & {
  readonly [nominal]: readonly ['AddDiscussionPollVoteInput'];
};
export type AddDiscussionPollVotePayload = AddDiscussionPollVotePayload__entity;
export type AddEnterpriseOrganizationMemberInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise which owns the organization. */
  readonly enterpriseId: string;
  /** The ID of the organization the users will be added to. */
  readonly organizationId: string;
  /** The role to assign the users in the organization */
  readonly role: Option<OrganizationMemberRole>;
  /** The IDs of the enterprise members to add. */
  readonly userIds: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['AddEnterpriseOrganizationMemberInput'];
};
export type AddEnterpriseOrganizationMemberPayload =
  AddEnterpriseOrganizationMemberPayload__entity;
export type AddEnterpriseSupportEntitlementInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Enterprise which the admin belongs to. */
  readonly enterpriseId: string;
  /** The login of a member who will receive the support entitlement. */
  readonly login: string;
} & {
  readonly [nominal]: readonly ['AddEnterpriseSupportEntitlementInput'];
};
export type AddEnterpriseSupportEntitlementPayload =
  AddEnterpriseSupportEntitlementPayload__entity;
export type AddLabelsToLabelableInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ids of the labels to add. */
  readonly labelIds: Type1__Option;
  /** The id of the labelable object to add labels to. */
  readonly labelableId: string;
  /**
   * The labels to add, each with optional `rationale` or a `suggest` flag that
   * stores the addition as a pending suggestion. Mutually exclusive with `labelIds`.
   */
  readonly labels: Type3__LabelUpdateInput;
} & {
  readonly [nominal]: readonly ['AddLabelsToLabelableInput'];
};
export type AddLabelsToLabelablePayload = AddLabelsToLabelablePayload__entity;
export type AddProjectCardInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The content of the card. Must be a member of the ProjectCardItem union */
  readonly contentId: Option<string>;
  /** The note on the card. */
  readonly note: Option<string>;
  /** The Node ID of the ProjectColumn. */
  readonly projectColumnId: string;
} & {
  readonly [nominal]: readonly ['AddProjectCardInput'];
};
export type AddProjectCardPayload = AddProjectCardPayload__entity;
export type AddProjectColumnInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The name of the column. */
  readonly name: string;
  /** The Node ID of the project. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['AddProjectColumnInput'];
};
export type AddProjectColumnPayload = AddProjectColumnPayload__entity;
export type AddProjectV2DraftIssueInput = {
  /** The IDs of the assignees of the draft issue. */
  readonly assigneeIds: Type1__Option;
  /** The body of the draft issue. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Project to add the draft issue to. */
  readonly projectId: string;
  /**
   * The title of the draft issue. A project item can also be created by providing
   * the URL of an Issue or Pull Request if you have access.
   */
  readonly title: string;
} & {
  readonly [nominal]: readonly ['AddProjectV2DraftIssueInput'];
};
export type AddProjectV2DraftIssuePayload =
  AddProjectV2DraftIssuePayload__entity;
export type AddProjectV2ItemByIdInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the Issue or Pull Request to add. */
  readonly contentId: string;
  /** The ID of the Project to add the item to. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['AddProjectV2ItemByIdInput'];
};
export type AddProjectV2ItemByIdPayload = AddProjectV2ItemByIdPayload__entity;
export type AddPullRequestCreationCapBypassUsersInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the repository. */
  readonly repositoryId: string;
  /** The Node IDs of the users to add to the bypass list. */
  readonly userIds: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['AddPullRequestCreationCapBypassUsersInput'];
};
export type AddPullRequestCreationCapBypassUsersPayload =
  AddPullRequestCreationCapBypassUsersPayload__entity;
export type AddPullRequestReviewCommentPayload =
  AddPullRequestReviewCommentPayload__entity;
export type AddPullRequestReviewPayload = AddPullRequestReviewPayload__entity;
export type AddPullRequestReviewThreadInput = {
  /** Body of the thread's first comment. */
  readonly body: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * The line of the blob to which the thread refers, required for line-level
   * threads. The end of the line range for multi-line comments.
   */
  readonly line: Option<number>;
  /** Path to the file being commented on. */
  readonly path: Option<string>;
  /** The node ID of the pull request reviewing */
  readonly pullRequestId: Option<string>;
  /** The Node ID of the review to modify. */
  readonly pullRequestReviewId: Option<string>;
  /** The side of the diff on which the line resides. For multi-line comments, this is the side for the end of the line range. */
  readonly side: Option<DiffSide>;
  /** The first line of the range to which the comment refers. */
  readonly startLine: Option<number>;
  /** The side of the diff on which the start line resides. */
  readonly startSide: Option<DiffSide>;
  /** The level at which the comments in the corresponding thread are targeted, can be a diff line or a file */
  readonly subjectType: Option<PullRequestReviewThreadSubjectType>;
} & {
  readonly [nominal]: readonly ['AddPullRequestReviewThreadInput'];
};
export type AddPullRequestReviewThreadPayload =
  AddPullRequestReviewThreadPayload__entity;
export type AddPullRequestReviewThreadReplyInput = {
  /** The text of the reply. */
  readonly body: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pending review to which the reply will belong. */
  readonly pullRequestReviewId: Option<string>;
  /** The Node ID of the thread to which this reply is being written. */
  readonly pullRequestReviewThreadId: string;
} & {
  readonly [nominal]: readonly ['AddPullRequestReviewThreadReplyInput'];
};
export type AddPullRequestReviewThreadReplyPayload =
  AddPullRequestReviewThreadReplyPayload__entity;
export type AddReactionInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The name of the emoji to react with. */
  readonly content: ReactionContent;
  /** The Node ID of the subject to modify. */
  readonly subjectId: string;
} & {
  readonly [nominal]: readonly ['AddReactionInput'];
};
export type AddReactionPayload = AddReactionPayload__entity;
export type AddRelatesToInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue. */
  readonly issueId: string;
  /** The ID of the related issue. */
  readonly relatedIssueId: string;
} & {
  readonly [nominal]: readonly ['AddRelatesToInput'];
};
export type AddRelatesToPayload = AddRelatesToPayload__entity;
export type AddStarInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Starrable ID to star. */
  readonly starrableId: string;
} & {
  readonly [nominal]: readonly ['AddStarInput'];
};
export type AddStarPayload = AddStarPayload__entity;
export type AddSubIssueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the issue. */
  readonly issueId: string;
  /** Option to replace parent issue if one already exists */
  readonly replaceParent: Option<boolean>;
  /** The id of the sub-issue. */
  readonly subIssueId: Option<string>;
  /** The url of the sub-issue. */
  readonly subIssueUrl: Option<string>;
} & {
  readonly [nominal]: readonly ['AddSubIssueInput'];
};
export type AddSubIssuePayload = AddSubIssuePayload__entity;
export type AddUpvoteInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the discussion or comment to upvote. */
  readonly subjectId: string;
} & {
  readonly [nominal]: readonly ['AddUpvoteInput'];
};
export type AddUpvotePayload = AddUpvotePayload__entity;
export type AddVerifiableDomainPayload = AddVerifiableDomainPayload__entity;
export type AddedToMergeQueueEvent = {
  /** The Node ID of the AddedToMergeQueueEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AddedToMergeQueueEvent'];
};
export type AddedToProjectEvent = {
  /** The Node ID of the AddedToProjectEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AddedToProjectEvent'];
};
export type AddedToProjectV2Event = {
  /** The Node ID of the AddedToProjectV2Event object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AddedToProjectV2Event'];
};
export type AddedToStackEvent = {
  /** The Node ID of the AddedToStackEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AddedToStackEvent'];
};
export type AgentAssignmentInput = {
  /** The base ref/branch for the repository. Defaults to the default branch if not provided. */
  readonly baseRef: Option<string>;
  /** Custom agent for Copilot. */
  readonly customAgent: Option<string>;
  /** Custom instructions for Copilot. */
  readonly customInstructions: Option<string>;
  /** The Node ID of the target repository where Copilot should work. Defaults to the issue's repository if not provided. */
  readonly targetRepositoryId: Option<string>;
} & {
  readonly [nominal]: readonly ['AgentAssignmentInput'];
};
export type AnnouncementBanner = AnnouncementBanner__entity;
export type App = {
  /** The Node ID of the App object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['App'];
};
export type ApplyPendingIssueSuggestionsInput = {
  /** The ID of the actor whose suggestions to apply. */
  readonly actorId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue the suggestions apply to. */
  readonly issueId: string;
  /** The pending suggestions to apply. */
  readonly suggestions: ReadonlyArray<PendingIssueSuggestionRef>;
} & {
  readonly [nominal]: readonly ['ApplyPendingIssueSuggestionsInput'];
};
export type ApplyPendingIssueSuggestionsPayload =
  ApplyPendingIssueSuggestionsPayload__entity;
export type ApproveDeploymentsInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Optional comment for approving deployments */
  readonly comment: Option<string>;
  /** The ids of environments to reject deployments */
  readonly environmentIds: ReadonlyArray<string>;
  /** The node ID of the workflow run containing the pending deployments. */
  readonly workflowRunId: string;
} & {
  readonly [nominal]: readonly ['ApproveDeploymentsInput'];
};
export type ApproveDeploymentsPayload = ApproveDeploymentsPayload__entity;
export type ApproveVerifiableDomainInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the verifiable domain to approve. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ApproveVerifiableDomainInput'];
};
export type ApproveVerifiableDomainPayload =
  ApproveVerifiableDomainPayload__entity;
export type ArchiveProjectV2ItemInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the ProjectV2Item to archive. */
  readonly itemId: string;
  /** The ID of the Project to archive the item from. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['ArchiveProjectV2ItemInput'];
};
export type ArchiveProjectV2ItemPayload = ArchiveProjectV2ItemPayload__entity;
export type ArchivePullRequestInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pull request to archive. */
  readonly pullRequestId: string;
} & {
  readonly [nominal]: readonly ['ArchivePullRequestInput'];
};
export type ArchivePullRequestPayload = ArchivePullRequestPayload__entity;
export type ArchiveRepositoryInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the repository to mark as archived. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['ArchiveRepositoryInput'];
};
export type ArchiveRepositoryPayload = ArchiveRepositoryPayload__entity;
export type AssignedEvent = {
  /** The Node ID of the AssignedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AssignedEvent'];
};
export type AssigneeConnection = AssigneeConnection__entity;
export type AssigneeEdge = AssigneeEdge__entity;
export type AssigneeUpdateInput = {
  /** The ID of the actor (user or bot) to assign. */
  readonly actorId: string;
  /** The confidence level the agent had when selecting this value. */
  readonly confidence: Option<IssueEventConfidenceLevel>;
  /** Optional rationale describing why this value was selected. Max 280 characters. */
  readonly rationale: Option<string>;
  /** If true, the value is stored as a pending suggestion for human review rather than being applied directly. */
  readonly suggest: Option<boolean>;
} & {
  readonly [nominal]: readonly ['AssigneeUpdateInput'];
};
export type Async<T> =
  & ({
    readonly kind: 'Async.Pending';
    readonly value: InfalliblePromise<null>;
  } | {
    readonly kind: 'Async.Ready';
    readonly value: T;
  })
  & {
    readonly [nominal]: readonly ['Async', (value: T) => T];
  };
export type AuditLogOrder = {
  /** The ordering direction. */
  readonly direction: Option<OrderDirection>;
  /** The field to order Audit Logs by. */
  readonly field: Option<AuditLogOrderField>;
} & {
  readonly [nominal]: readonly ['AuditLogOrder'];
};
export type AuditLogOrderField = {
  readonly kind: 'AuditLogOrderField.CREATED_AT';
  readonly value: null;
};
export type AutoMergeDisabledEvent = {
  /** The Node ID of the AutoMergeDisabledEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AutoMergeDisabledEvent'];
};
export type AutoMergeEnabledEvent = {
  /** The Node ID of the AutoMergeEnabledEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AutoMergeEnabledEvent'];
};
export type AutoMergeRequest = AutoMergeRequest__entity;
export type AutoRebaseEnabledEvent = {
  /** The Node ID of the AutoRebaseEnabledEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AutoRebaseEnabledEvent'];
};
export type AutoSquashEnabledEvent = {
  /** The Node ID of the AutoSquashEnabledEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AutoSquashEnabledEvent'];
};
export type AutomaticBaseChangeFailedEvent = {
  /** The Node ID of the AutomaticBaseChangeFailedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AutomaticBaseChangeFailedEvent'];
};
export type AutomaticBaseChangeSucceededEvent = {
  /** The Node ID of the AutomaticBaseChangeSucceededEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['AutomaticBaseChangeSucceededEvent'];
};
export type BaseRefChangedEvent = {
  /** The Node ID of the BaseRefChangedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BaseRefChangedEvent'];
};
export type BaseRefDeletedEvent = {
  /** The Node ID of the BaseRefDeletedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BaseRefDeletedEvent'];
};
export type BaseRefForcePushedEvent = {
  /** The Node ID of the BaseRefForcePushedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BaseRefForcePushedEvent'];
};
export type Blame = Blame__entity;
export type BlameRange = BlameRange__entity;
export type Blob = {
  /** The Node ID of the Blob object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Blob'];
};
export type BlockedByAddedEvent = {
  /** The Node ID of the BlockedByAddedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BlockedByAddedEvent'];
};
export type BlockedByRemovedEvent = {
  /** The Node ID of the BlockedByRemovedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BlockedByRemovedEvent'];
};
export type BlockingAddedEvent = {
  /** The Node ID of the BlockingAddedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BlockingAddedEvent'];
};
export type BlockingRemovedEvent = {
  /** The Node ID of the BlockingRemovedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BlockingRemovedEvent'];
};
export type Bot = {
  /** The Node ID of the Bot object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Bot'];
};
export type BranchNamePatternParameters = BranchNamePatternParameters__entity;
export type BranchNamePatternParametersInput = Type4__Option & {
  readonly [nominal]: readonly ['BranchNamePatternParametersInput'];
};
export type BranchProtectionRule = {
  /** The Node ID of the BranchProtectionRule object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BranchProtectionRule'];
};
export type BranchProtectionRuleConflict = BranchProtectionRuleConflict__entity;
export type BranchProtectionRuleConflictConnection =
  BranchProtectionRuleConflictConnection__entity;
export type BranchProtectionRuleConflictEdge =
  BranchProtectionRuleConflictEdge__entity;
export type BranchProtectionRuleConnection =
  BranchProtectionRuleConnection__entity;
export type BranchProtectionRuleEdge = BranchProtectionRuleEdge__entity;
export type BulkSponsorship = {
  /** The amount to pay to the sponsorable in US dollars. Valid values: 1-12000. */
  readonly amount: number;
  /** The ID of the user or organization who is receiving the sponsorship. Required if sponsorableLogin is not given. */
  readonly sponsorableId: Option<string>;
  /** The username of the user or organization who is receiving the sponsorship. Required if sponsorableId is not given. */
  readonly sponsorableLogin: Option<string>;
} & {
  readonly [nominal]: readonly ['BulkSponsorship'];
};
export type BypassForcePushAllowance = {
  /** The Node ID of the BypassForcePushAllowance object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BypassForcePushAllowance'];
};
export type BypassForcePushAllowanceConnection =
  BypassForcePushAllowanceConnection__entity;
export type BypassForcePushAllowanceEdge = BypassForcePushAllowanceEdge__entity;
export type BypassPullRequestAllowance = {
  /** The Node ID of the BypassPullRequestAllowance object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BypassPullRequestAllowance'];
};
export type BypassPullRequestAllowanceConnection =
  BypassPullRequestAllowanceConnection__entity;
export type BypassPullRequestAllowanceEdge =
  BypassPullRequestAllowanceEdge__entity;
export type CVSS = CVSS__entity;
export type CWE = {
  /** The Node ID of the CWE object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CWE'];
};
export type CWEConnection = CWEConnection__entity;
export type CWEEdge = CWEEdge__entity;
export type CancelEnterpriseAdminInvitationInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pending enterprise administrator invitation. */
  readonly invitationId: string;
} & {
  readonly [nominal]: readonly ['CancelEnterpriseAdminInvitationInput'];
};
export type CancelEnterpriseAdminInvitationPayload =
  CancelEnterpriseAdminInvitationPayload__entity;
export type CancelEnterpriseMemberInvitationInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pending enterprise member invitation. */
  readonly invitationId: string;
} & {
  readonly [nominal]: readonly ['CancelEnterpriseMemberInvitationInput'];
};
export type CancelEnterpriseMemberInvitationPayload =
  CancelEnterpriseMemberInvitationPayload__entity;
export type CancelSponsorshipInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * The ID of the user or organization who is acting as the sponsor, paying for
   * the sponsorship. Required if sponsorLogin is not given.
   */
  readonly sponsorId: Option<string>;
  /**
   * The username of the user or organization who is acting as the sponsor, paying
   * for the sponsorship. Required if sponsorId is not given.
   */
  readonly sponsorLogin: Option<string>;
  /** The ID of the user or organization who is receiving the sponsorship. Required if sponsorableLogin is not given. */
  readonly sponsorableId: Option<string>;
  /** The username of the user or organization who is receiving the sponsorship. Required if sponsorableId is not given. */
  readonly sponsorableLogin: Option<string>;
} & {
  readonly [nominal]: readonly ['CancelSponsorshipInput'];
};
export type CancelSponsorshipPayload = CancelSponsorshipPayload__entity;
export type ChangeUserStatusPayload = ChangeUserStatusPayload__entity;
export type CheckAnnotation = CheckAnnotation__entity;
export type CheckAnnotationConnection = CheckAnnotationConnection__entity;
export type CheckAnnotationData = {
  /** Represents an annotation's information level */
  readonly annotationLevel: CheckAnnotationLevel;
  /** The location of the annotation */
  readonly location: CheckAnnotationRange;
  /** A short description of the feedback for these lines of code. */
  readonly message: string;
  /** The path of the file to add an annotation to. */
  readonly path: string;
  /** Details about this annotation. */
  readonly rawDetails: Option<string>;
  /** The title that represents the annotation. */
  readonly title: Option<string>;
} & {
  readonly [nominal]: readonly ['CheckAnnotationData'];
};
export type CheckAnnotationEdge = CheckAnnotationEdge__entity;
export type CheckAnnotationLevel = {
  readonly kind: 'CheckAnnotationLevel.FAILURE';
  readonly value: null;
} | {
  readonly kind: 'CheckAnnotationLevel.NOTICE';
  readonly value: null;
} | {
  readonly kind: 'CheckAnnotationLevel.WARNING';
  readonly value: null;
};
export type CheckAnnotationPosition = CheckAnnotationPosition__entity;
export type CheckAnnotationRange = {
  /** The ending column of the range. */
  readonly endColumn: Option<number>;
  /** The ending line of the range. */
  readonly endLine: number;
  /** The starting column of the range. */
  readonly startColumn: Option<number>;
  /** The starting line of the range. */
  readonly startLine: number;
} & {
  readonly [nominal]: readonly ['CheckAnnotationRange'];
};
export type CheckAnnotationSpan = CheckAnnotationSpan__entity;
export type CheckConclusionState = {
  readonly kind: 'CheckConclusionState.ACTION_REQUIRED';
  readonly value: null;
} | {
  readonly kind: 'CheckConclusionState.CANCELLED';
  readonly value: null;
} | {
  readonly kind: 'CheckConclusionState.FAILURE';
  readonly value: null;
} | {
  readonly kind: 'CheckConclusionState.NEUTRAL';
  readonly value: null;
} | {
  readonly kind: 'CheckConclusionState.SKIPPED';
  readonly value: null;
} | {
  readonly kind: 'CheckConclusionState.STALE';
  readonly value: null;
} | {
  readonly kind: 'CheckConclusionState.STARTUP_FAILURE';
  readonly value: null;
} | {
  readonly kind: 'CheckConclusionState.SUCCESS';
  readonly value: null;
} | {
  readonly kind: 'CheckConclusionState.TIMED_OUT';
  readonly value: null;
};
export type CheckRun = {
  /** The Node ID of the CheckRun object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CheckRun'];
};
export type CheckRunAction = {
  /** A short explanation of what this action would do. */
  readonly description: string;
  /** A reference for the action on the integrator's system.  */
  readonly identifier: string;
  /** The text to be displayed on a button in the web UI. */
  readonly label: string;
} & {
  readonly [nominal]: readonly ['CheckRunAction'];
};
export type CheckRunConnection = CheckRunConnection__entity;
export type CheckRunEdge = CheckRunEdge__entity;
export type CheckRunFilter = {
  /** Filters the check runs created by this application ID. */
  readonly appId: Option<number>;
  /** Filters the check runs by this name. */
  readonly checkName: Option<string>;
  /** Filters the check runs by this type. */
  readonly checkType: Option<CheckRunType>;
  /** Filters the check runs by these conclusions. */
  readonly conclusions: Option<ReadonlyArray<CheckConclusionState>>;
  /** Filters the check runs by this status. Superceded by statuses. */
  readonly status: Option<CheckStatusState>;
  /** Filters the check runs by this status. Overrides status. */
  readonly statuses: Option<ReadonlyArray<CheckStatusState>>;
} & {
  readonly [nominal]: readonly ['CheckRunFilter'];
};
export type CheckRunState = {
  readonly kind: 'CheckRunState.ACTION_REQUIRED';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.CANCELLED';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.COMPLETED';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.FAILURE';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.IN_PROGRESS';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.NEUTRAL';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.PENDING';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.QUEUED';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.SKIPPED';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.STALE';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.STARTUP_FAILURE';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.SUCCESS';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.TIMED_OUT';
  readonly value: null;
} | {
  readonly kind: 'CheckRunState.WAITING';
  readonly value: null;
};
export type CheckRunStateCount = CheckRunStateCount__entity;
export type CheckRunType = {
  readonly kind: 'CheckRunType.ALL';
  readonly value: null;
} | {
  readonly kind: 'CheckRunType.LATEST';
  readonly value: null;
};
export type CheckStatusState = {
  readonly kind: 'CheckStatusState.COMPLETED';
  readonly value: null;
} | {
  readonly kind: 'CheckStatusState.IN_PROGRESS';
  readonly value: null;
} | {
  readonly kind: 'CheckStatusState.PENDING';
  readonly value: null;
} | {
  readonly kind: 'CheckStatusState.QUEUED';
  readonly value: null;
} | {
  readonly kind: 'CheckStatusState.REQUESTED';
  readonly value: null;
} | {
  readonly kind: 'CheckStatusState.WAITING';
  readonly value: null;
};
export type CheckStep = CheckStep__entity;
export type CheckStepConnection = CheckStepConnection__entity;
export type CheckStepEdge = CheckStepEdge__entity;
export type CheckSuite = {
  /** The Node ID of the CheckSuite object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CheckSuite'];
};
export type CheckSuiteAutoTriggerPreference = {
  /** The node ID of the application that owns the check suite. */
  readonly appId: string;
  /** Set to `true` to enable automatic creation of CheckSuite events upon pushes to the repository. */
  readonly setting: boolean;
} & {
  readonly [nominal]: readonly ['CheckSuiteAutoTriggerPreference'];
};
export type CheckSuiteConnection = CheckSuiteConnection__entity;
export type CheckSuiteEdge = CheckSuiteEdge__entity;
export type CheckSuiteFilter = {
  /** Filters the check suites created by this application ID. */
  readonly appId: Option<number>;
  /** Filters the check suites by this name. */
  readonly checkName: Option<string>;
} & {
  readonly [nominal]: readonly ['CheckSuiteFilter'];
};
export type ClearLabelsFromLabelableInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the labelable object to clear the labels from. */
  readonly labelableId: string;
} & {
  readonly [nominal]: readonly ['ClearLabelsFromLabelableInput'];
};
export type ClearLabelsFromLabelablePayload =
  ClearLabelsFromLabelablePayload__entity;
export type ClearProjectV2ItemFieldValueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the field to be cleared. */
  readonly fieldId: string;
  /** The ID of the item to be cleared. */
  readonly itemId: string;
  /** The ID of the Project. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['ClearProjectV2ItemFieldValueInput'];
};
export type ClearProjectV2ItemFieldValuePayload =
  ClearProjectV2ItemFieldValuePayload__entity;
export type CloneProjectInput = {
  /** The description of the project. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Whether or not to clone the source project's workflows. */
  readonly includeWorkflows: boolean;
  /** The name of the project. */
  readonly name: string;
  /** The visibility of the project, defaults to false (private). */
  readonly public: Option<boolean>;
  /** The source project to clone. */
  readonly sourceId: string;
  /** The owner ID to create the project under. */
  readonly targetOwnerId: string;
} & {
  readonly [nominal]: readonly ['CloneProjectInput'];
};
export type CloneProjectPayload = CloneProjectPayload__entity;
export type CloneTemplateRepositoryInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** A short description of the new repository. */
  readonly description: Option<string>;
  /**
   * Whether to copy all branches from the template to the new repository. Defaults
   * to copying only the default branch of the template.
   */
  readonly includeAllBranches: Option<boolean>;
  /** The name of the new repository. */
  readonly name: string;
  /** The ID of the owner for the new repository. */
  readonly ownerId: string;
  /** The Node ID of the template repository. */
  readonly repositoryId: string;
  /** Indicates the repository's visibility level. */
  readonly visibility: RepositoryVisibility;
} & {
  readonly [nominal]: readonly ['CloneTemplateRepositoryInput'];
};
export type CloneTemplateRepositoryPayload =
  CloneTemplateRepositoryPayload__entity;
export type CloseDiscussionInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the discussion to be closed. */
  readonly discussionId: string;
  /** The reason why the discussion is being closed. */
  readonly reason: Option<DiscussionCloseReason>;
} & {
  readonly [nominal]: readonly ['CloseDiscussionInput'];
};
export type CloseDiscussionPayload = CloseDiscussionPayload__entity;
export type CloseIssueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The confidence level the agent had when suggesting this close. Only meaningful when isSuggestion is true. */
  readonly confidence: Option<IssueEventConfidenceLevel>;
  /** ID of the issue that this is a duplicate of. */
  readonly duplicateIssueId: Option<string>;
  /** If true, the close action is stored as a pending suggestion for human review rather than being applied directly. */
  readonly isSuggestion: Option<boolean>;
  /** ID of the issue to be closed. */
  readonly issueId: string;
  /** Optional rationale describing why the issue should be closed. Max 280 characters. */
  readonly rationale: Option<string>;
  /** The reason the issue is to be closed. */
  readonly stateReason: Option<IssueClosedStateReason>;
} & {
  readonly [nominal]: readonly ['CloseIssueInput'];
};
export type CloseIssuePayload = CloseIssuePayload__entity;
export type ClosePullRequestInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the pull request to be closed. */
  readonly pullRequestId: string;
} & {
  readonly [nominal]: readonly ['ClosePullRequestInput'];
};
export type ClosePullRequestPayload = ClosePullRequestPayload__entity;
export type ClosedEvent = {
  /** The Node ID of the ClosedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ClosedEvent'];
};
export type CodeCoverageParameters = CodeCoverageParameters__entity;
export type CodeCoverageParametersInput = {
  /**
   * The maximum percentage points that line coverage may drop relative to the
   * default branch. Pull requests that reduce line coverage by more than this
   * amount will be blocked.
   */
  readonly maxCoverageDrop: Option<number>;
  /**
   * The absolute minimum line coverage percentage required. Pull requests with
   * line coverage below this threshold will be blocked.
   */
  readonly minimumCoverage: Option<number>;
} & {
  readonly [nominal]: readonly ['CodeCoverageParametersInput'];
};
export type CodeOfConduct = {
  /** The Node ID of the CodeOfConduct object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CodeOfConduct'];
};
export type CodeQualityParameters = CodeQualityParameters__entity;
export type CodeQualityParametersInput = {
  /** The lowest severity level at which code quality reviews need to be resolved before commits can be merged. */
  readonly severity: CodeQualitySeverity;
} & {
  readonly [nominal]: readonly ['CodeQualityParametersInput'];
};
export type CodeQualitySeverity = {
  readonly kind: 'CodeQualitySeverity.ALL';
  readonly value: null;
} | {
  readonly kind: 'CodeQualitySeverity.ERRORS';
  readonly value: null;
} | {
  readonly kind: 'CodeQualitySeverity.NOTES';
  readonly value: null;
} | {
  readonly kind: 'CodeQualitySeverity.WARNINGS';
  readonly value: null;
};
export type CodeScanningParameters = CodeScanningParameters__entity;
export type CodeScanningParametersInput = {
  /** Tools that must provide code scanning results for this rule to pass. */
  readonly codeScanningTools: ReadonlyArray<CodeScanningToolInput>;
} & {
  readonly [nominal]: readonly ['CodeScanningParametersInput'];
};
export type CodeScanningTool = CodeScanningTool__entity;
export type CodeScanningToolInput = {
  /**
   * The severity level at which code scanning results that raise alerts block a
   * reference update. For more information on alert severity levels, see "[About code scanning alerts](${externalDocsUrl}/code-security/code-scanning/managing-code-scanning-alerts/about-code-scanning-alerts#about-alert-severity-and-security-severity-levels)."
   */
  readonly alertsThreshold: string;
  /**
   * The severity level at which code scanning results that raise security alerts
   * block a reference update. For more information on security severity levels,
   * see "[About code scanning alerts](${externalDocsUrl}/code-security/code-scanning/managing-code-scanning-alerts/about-code-scanning-alerts#about-alert-severity-and-security-severity-levels)."
   */
  readonly securityAlertsThreshold: string;
  /** The name of a code scanning tool */
  readonly tool: string;
} & {
  readonly [nominal]: readonly ['CodeScanningToolInput'];
};
export type CollaboratorAffiliation = {
  readonly kind: 'CollaboratorAffiliation.ALL';
  readonly value: null;
} | {
  readonly kind: 'CollaboratorAffiliation.DIRECT';
  readonly value: null;
} | {
  readonly kind: 'CollaboratorAffiliation.OUTSIDE';
  readonly value: null;
};
export type CommentAuthorAssociation = {
  readonly kind: 'CommentAuthorAssociation.COLLABORATOR';
  readonly value: null;
} | {
  readonly kind: 'CommentAuthorAssociation.CONTRIBUTOR';
  readonly value: null;
} | {
  readonly kind: 'CommentAuthorAssociation.FIRST_TIMER';
  readonly value: null;
} | {
  readonly kind: 'CommentAuthorAssociation.FIRST_TIME_CONTRIBUTOR';
  readonly value: null;
} | {
  readonly kind: 'CommentAuthorAssociation.MANNEQUIN';
  readonly value: null;
} | {
  readonly kind: 'CommentAuthorAssociation.MEMBER';
  readonly value: null;
} | {
  readonly kind: 'CommentAuthorAssociation.NONE';
  readonly value: null;
} | {
  readonly kind: 'CommentAuthorAssociation.OWNER';
  readonly value: null;
};
export type CommentCannotUpdateReason = {
  readonly kind: 'CommentCannotUpdateReason.ARCHIVED';
  readonly value: null;
} | {
  readonly kind: 'CommentCannotUpdateReason.DENIED';
  readonly value: null;
} | {
  readonly kind: 'CommentCannotUpdateReason.INSUFFICIENT_ACCESS';
  readonly value: null;
} | {
  readonly kind: 'CommentCannotUpdateReason.LOCKED';
  readonly value: null;
} | {
  readonly kind: 'CommentCannotUpdateReason.LOGIN_REQUIRED';
  readonly value: null;
} | {
  readonly kind: 'CommentCannotUpdateReason.MAINTENANCE';
  readonly value: null;
} | {
  readonly kind: 'CommentCannotUpdateReason.VERIFIED_EMAIL_REQUIRED';
  readonly value: null;
};
export type CommentDeletedEvent = {
  /** The Node ID of the CommentDeletedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CommentDeletedEvent'];
};
export type Commit = {
  /** The Node ID of the Commit object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Commit'];
};
export type CommitAuthor = {
  /** Email addresses to filter by. Commits authored by any of the specified email addresses will be returned. */
  readonly emails: Type1__Option;
  /**
   * ID of a User to filter by. If non-null, only commits authored by this user
   * will be returned. This field takes precedence over emails.
   */
  readonly id: Option<string>;
} & {
  readonly [nominal]: readonly ['CommitAuthor'];
};
export type CommitAuthorEmailPatternParameters =
  CommitAuthorEmailPatternParameters__entity;
export type CommitAuthorEmailPatternParametersInput = Type4__Option & {
  readonly [nominal]: readonly ['CommitAuthorEmailPatternParametersInput'];
};
export type CommitComment = {
  /** The Node ID of the CommitComment object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CommitComment'];
};
export type CommitCommentConnection = CommitCommentConnection__entity;
export type CommitCommentEdge = CommitCommentEdge__entity;
export type CommitCommentThread = {
  /** The Node ID of the CommitCommentThread object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CommitCommentThread'];
};
export type CommitConnection = CommitConnection__entity;
export type CommitContributionOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field by which to order commit contributions. */
  readonly field: CommitContributionOrderField;
} & {
  readonly [nominal]: readonly ['CommitContributionOrder'];
};
export type CommitContributionOrderField = {
  readonly kind: 'CommitContributionOrderField.COMMIT_COUNT';
  readonly value: null;
} | {
  readonly kind: 'CommitContributionOrderField.OCCURRED_AT';
  readonly value: null;
};
export type CommitContributionsByRepository =
  CommitContributionsByRepository__entity;
export type CommitEdge = CommitEdge__entity;
export type CommitHistoryConnection = CommitHistoryConnection__entity;
export type CommitMessage = {
  /** The body of the message. */
  readonly body: Option<string>;
  /** The headline of the message. */
  readonly headline: string;
} & {
  readonly [nominal]: readonly ['CommitMessage'];
};
export type CommitMessagePatternParameters =
  CommitMessagePatternParameters__entity;
export type CommitMessagePatternParametersInput = Type4__Option & {
  readonly [nominal]: readonly ['CommitMessagePatternParametersInput'];
};
export type CommittableBranch = {
  /** The unqualified name of the branch to append the commit to. */
  readonly branchName: Option<string>;
  /** The Node ID of the Ref to be updated. */
  readonly id: Option<string>;
  /** The nameWithOwner of the repository to commit to. */
  readonly repositoryNameWithOwner: Option<string>;
} & {
  readonly [nominal]: readonly ['CommittableBranch'];
};
export type CommitterEmailPatternParameters =
  CommitterEmailPatternParameters__entity;
export type CommitterEmailPatternParametersInput = Type4__Option & {
  readonly [nominal]: readonly ['CommitterEmailPatternParametersInput'];
};
export type Comparison = {
  /** The Node ID of the Comparison object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Comparison'];
};
export type ComparisonCommitConnection = ComparisonCommitConnection__entity;
export type ComparisonStatus = {
  readonly kind: 'ComparisonStatus.AHEAD';
  readonly value: null;
} | {
  readonly kind: 'ComparisonStatus.BEHIND';
  readonly value: null;
} | {
  readonly kind: 'ComparisonStatus.DIVERGED';
  readonly value: null;
} | {
  readonly kind: 'ComparisonStatus.IDENTICAL';
  readonly value: null;
};
export type ConnectedEvent = {
  /** The Node ID of the ConnectedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ConnectedEvent'];
};
export type ContentWarning = ContentWarning__entity;
export type ContributingGuidelines = ContributingGuidelines__entity;
export type ContributionCalendar = ContributionCalendar__entity;
export type ContributionCalendarDay = ContributionCalendarDay__entity;
export type ContributionCalendarMonth = ContributionCalendarMonth__entity;
export type ContributionCalendarWeek = ContributionCalendarWeek__entity;
export type ContributionLevel = {
  readonly kind: 'ContributionLevel.FIRST_QUARTILE';
  readonly value: null;
} | {
  readonly kind: 'ContributionLevel.FOURTH_QUARTILE';
  readonly value: null;
} | {
  readonly kind: 'ContributionLevel.NONE';
  readonly value: null;
} | {
  readonly kind: 'ContributionLevel.SECOND_QUARTILE';
  readonly value: null;
} | {
  readonly kind: 'ContributionLevel.THIRD_QUARTILE';
  readonly value: null;
};
export type ContributionOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
} & {
  readonly [nominal]: readonly ['ContributionOrder'];
};
export type ContributionsCollection = ContributionsCollection__entity;
export type ConvertProjectCardNoteToIssueInput = {
  /** The body of the newly created issue. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ProjectCard ID to convert. */
  readonly projectCardId: string;
  /** The ID of the repository to create the issue in. */
  readonly repositoryId: string;
  /** The title of the newly created issue. Defaults to the card's note text. */
  readonly title: Option<string>;
} & {
  readonly [nominal]: readonly ['ConvertProjectCardNoteToIssueInput'];
};
export type ConvertProjectCardNoteToIssuePayload =
  ConvertProjectCardNoteToIssuePayload__entity;
export type ConvertProjectV2DraftIssueItemToIssueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the draft issue ProjectV2Item to convert. */
  readonly itemId: string;
  /** The ID of the repository to create the issue in. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['ConvertProjectV2DraftIssueItemToIssueInput'];
};
export type ConvertProjectV2DraftIssueItemToIssuePayload =
  ConvertProjectV2DraftIssueItemToIssuePayload__entity;
export type ConvertPullRequestToDraftInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the pull request to convert to draft */
  readonly pullRequestId: string;
} & {
  readonly [nominal]: readonly ['ConvertPullRequestToDraftInput'];
};
export type ConvertPullRequestToDraftPayload =
  ConvertPullRequestToDraftPayload__entity;
export type ConvertToDraftEvent = {
  /** The Node ID of the ConvertToDraftEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ConvertToDraftEvent'];
};
export type ConvertedFromDraftEvent = {
  /** The Node ID of the ConvertedFromDraftEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ConvertedFromDraftEvent'];
};
export type ConvertedNoteToIssueEvent = {
  /** The Node ID of the ConvertedNoteToIssueEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ConvertedNoteToIssueEvent'];
};
export type ConvertedToDiscussionEvent = {
  /** The Node ID of the ConvertedToDiscussionEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ConvertedToDiscussionEvent'];
};
export type CopilotCodeReviewEffort = {
  readonly kind: 'CopilotCodeReviewEffort.ADAPTIVE';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewEffort.BALANCED';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewEffort.LITE';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewEffort.MAX';
  readonly value: null;
};
export type CopilotCodeReviewEffortLevel = {
  readonly kind: 'CopilotCodeReviewEffortLevel.ADAPTIVE';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewEffortLevel.BALANCED';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewEffortLevel.LITE';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewEffortLevel.MAX';
  readonly value: null;
};
export type CopilotCodeReviewParameters = CopilotCodeReviewParameters__entity;
export type CopilotCodeReviewParametersInput = {
  /** Copilot automatically reviews draft pull requests before they are marked as ready for review. */
  readonly reviewDraftPullRequests: Option<boolean>;
  /** Copilot automatically reviews each new push to the pull request. */
  readonly reviewOnPush: Option<boolean>;
} & {
  readonly [nominal]: readonly ['CopilotCodeReviewParametersInput'];
};
export type CopilotCodeReviewRequestReason = {
  readonly kind: 'CopilotCodeReviewRequestReason.ACTOR_INELIGIBLE';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewRequestReason.APP_NOT_INSTALLED';
  readonly value: null;
} | {
  readonly kind:
    'CopilotCodeReviewRequestReason.LICENSED_ORGANIZATION_UNAVAILABLE';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewRequestReason.NO_QUOTA_REMAINING';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewRequestReason.REPOSITORY_INELIGIBLE';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewRequestReason.REQUEST_CONFLICT';
  readonly value: null;
};
export type CopilotCodeReviewRunnerConfiguredBy = {
  readonly kind: 'CopilotCodeReviewRunnerConfiguredBy.CODE_REVIEW';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewRunnerConfiguredBy.CODING_AGENT';
  readonly value: null;
};
export type CopilotCodeReviewRunnerType = {
  readonly kind: 'CopilotCodeReviewRunnerType.LABELED';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewRunnerType.STANDARD';
  readonly value: null;
};
export type CopilotCodeReviewSeverity = {
  readonly kind: 'CopilotCodeReviewSeverity.HIGH';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewSeverity.LOW';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewSeverity.MEDIUM';
  readonly value: null;
};
export type CopilotCodeReviewSeverityFilter = {
  readonly kind: 'CopilotCodeReviewSeverityFilter.LOW';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewSeverityFilter.LOW_AND_MEDIUM';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewSeverityFilter.NO_FILTER';
  readonly value: null;
};
export type CopilotCodeReviewSource = CopilotCodeReviewSource__entity;
export type CopilotCodeReviewSourceKind = {
  readonly kind: 'CopilotCodeReviewSourceKind.CUSTOM_INSTRUCTIONS';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewSourceKind.MCP';
  readonly value: null;
} | {
  readonly kind: 'CopilotCodeReviewSourceKind.SKILL';
  readonly value: null;
};
export type CopilotEndpoints = CopilotEndpoints__entity;
export type CopyProjectV2Input = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Include draft issues in the new project */
  readonly includeDraftIssues: Option<boolean>;
  /** The owner ID of the new project. */
  readonly ownerId: string;
  /** The ID of the source Project to copy. */
  readonly projectId: string;
  /** The title of the project. */
  readonly title: string;
} & {
  readonly [nominal]: readonly ['CopyProjectV2Input'];
};
export type CopyProjectV2Payload = CopyProjectV2Payload__entity;
export type CreateAttributionInvitationInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the owner scoping the reattributable data. */
  readonly ownerId: string;
  /** The Node ID of the account owning the data to reattribute. */
  readonly sourceId: string;
  /** The Node ID of the account which may claim the data. */
  readonly targetId: string;
} & {
  readonly [nominal]: readonly ['CreateAttributionInvitationInput'];
};
export type CreateAttributionInvitationPayload =
  CreateAttributionInvitationPayload__entity;
export type CreateBranchProtectionRuleInput = {
  /** Can this branch be deleted. */
  readonly allowsDeletions: Option<boolean>;
  /** Are force pushes allowed on this branch. */
  readonly allowsForcePushes: Option<boolean>;
  /** Is branch creation a protected operation. */
  readonly blocksCreations: Option<boolean>;
  /** A list of User, Team, or App IDs allowed to bypass force push targeting matching branches. */
  readonly bypassForcePushActorIds: Type1__Option;
  /** A list of User, Team, or App IDs allowed to bypass pull requests targeting matching branches. */
  readonly bypassPullRequestActorIds: Type1__Option;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Will new commits pushed to matching branches dismiss pull request review approvals. */
  readonly dismissesStaleReviews: Option<boolean>;
  /** Can admins override branch protection. */
  readonly isAdminEnforced: Option<boolean>;
  /**
   * Whether users can pull changes from upstream when the branch is locked. Set to
   * `true` to allow fork syncing. Set to `false` to prevent fork syncing.
   */
  readonly lockAllowsFetchAndMerge: Option<boolean>;
  /** Whether to set the branch as read-only. If this is true, users will not be able to push to the branch. */
  readonly lockBranch: Option<boolean>;
  /** The glob-like pattern used to determine matching branches. */
  readonly pattern: string;
  /** A list of User, Team, or App IDs allowed to push to matching branches. */
  readonly pushActorIds: Type1__Option;
  /** The global relay id of the repository in which a new branch protection rule should be created in. */
  readonly repositoryId: string;
  /** Whether the most recent push must be approved by someone other than the person who pushed it */
  readonly requireLastPushApproval: Option<boolean>;
  /** Number of approving reviews required to update matching branches. */
  readonly requiredApprovingReviewCount: Option<number>;
  /** The list of required deployment environments */
  readonly requiredDeploymentEnvironments: Type1__Option;
  /** List of required status check contexts that must pass for commits to be accepted to matching branches. */
  readonly requiredStatusCheckContexts: Type1__Option;
  /** The list of required status checks */
  readonly requiredStatusChecks: Type5__RequiredStatusCheckInput;
  /** Are approving reviews required to update matching branches. */
  readonly requiresApprovingReviews: Option<boolean>;
  /** Are reviews from code owners required to update matching branches. */
  readonly requiresCodeOwnerReviews: Option<boolean>;
  /** Are commits required to be signed. */
  readonly requiresCommitSignatures: Option<boolean>;
  /** Are conversations required to be resolved before merging. */
  readonly requiresConversationResolution: Option<boolean>;
  /** Are successful deployments required before merging. */
  readonly requiresDeployments: Option<boolean>;
  /** Are merge commits prohibited from being pushed to this branch. */
  readonly requiresLinearHistory: Option<boolean>;
  /** Are status checks required to update matching branches. */
  readonly requiresStatusChecks: Option<boolean>;
  /** Are branches required to be up to date before merging. */
  readonly requiresStrictStatusChecks: Option<boolean>;
  /** Is pushing to matching branches restricted. */
  readonly restrictsPushes: Option<boolean>;
  /** Is dismissal of pull request reviews restricted. */
  readonly restrictsReviewDismissals: Option<boolean>;
  /** A list of User, Team, or App IDs allowed to dismiss reviews on pull requests targeting matching branches. */
  readonly reviewDismissalActorIds: Type1__Option;
} & {
  readonly [nominal]: readonly ['CreateBranchProtectionRuleInput'];
};
export type CreateBranchProtectionRulePayload =
  CreateBranchProtectionRulePayload__entity;
export type CreateCheckRunPayload = CreateCheckRunPayload__entity;
export type CreateCheckSuitePayload = CreateCheckSuitePayload__entity;
export type CreateCommitOnBranchPayload = CreateCommitOnBranchPayload__entity;
export type CreateDeploymentInput = {
  /** Attempt to automatically merge the default branch into the requested ref, defaults to true. */
  readonly autoMerge: Option<boolean>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Short description of the deployment. */
  readonly description: Option<string>;
  /** Name for the target deployment environment. */
  readonly environment: Option<string>;
  /** JSON payload with extra information about the deployment. */
  readonly payload: Option<string>;
  /** The node ID of the ref to be deployed. */
  readonly refId: string;
  /** The node ID of the repository. */
  readonly repositoryId: string;
  /**
   * The status contexts to verify against commit status checks. To bypass required
   * contexts, pass an empty array. Defaults to all unique contexts.
   */
  readonly requiredContexts: Type1__Option;
  /** Specifies a task to execute. */
  readonly task: Option<string>;
} & {
  readonly [nominal]: readonly ['CreateDeploymentInput'];
};
export type CreateDeploymentPayload = CreateDeploymentPayload__entity;
export type CreateDeploymentStatusInput = {
  /**
   * Adds a new inactive status to all non-transient, non-production environment
   * deployments with the same repository and environment name as the created
   * status's deployment.
   */
  readonly autoInactive: Option<boolean>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The node ID of the deployment. */
  readonly deploymentId: string;
  /** A short description of the status. Maximum length of 140 characters. */
  readonly description: Option<string>;
  /** If provided, updates the environment of the deploy. Otherwise, does not modify the environment. */
  readonly environment: Option<string>;
  /** Sets the URL for accessing your environment. */
  readonly environmentUrl: Option<string>;
  /**
   * The log URL to associate with this status.       This URL should contain
   * output to keep the user updated while the task is running       or serve as
   * historical information for what happened in the deployment.
   */
  readonly logUrl: Option<string>;
  /** The state of the deployment. */
  readonly state: DeploymentStatusState;
} & {
  readonly [nominal]: readonly ['CreateDeploymentStatusInput'];
};
export type CreateDeploymentStatusPayload =
  CreateDeploymentStatusPayload__entity;
export type CreateDiscussionInput = {
  /** The body of the discussion. */
  readonly body: string;
  /** The id of the discussion category to associate with this discussion. */
  readonly categoryId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the repository on which to create the discussion. */
  readonly repositoryId: string;
  /** The title of the discussion. */
  readonly title: string;
} & {
  readonly [nominal]: readonly ['CreateDiscussionInput'];
};
export type CreateDiscussionPayload = CreateDiscussionPayload__entity;
export type CreateEnterpriseOrganizationInput = {
  /**
   * The logins of additional organization owners. Listed users are invited unless
   * owner invitations are disabled, in which case they are added directly.
   * Installation requests also add existing enterprise members directly.
   */
  readonly adminLogins: ReadonlyArray<string>;
  /** The email used for sending billing receipts. */
  readonly billingEmail: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise owning the new organization. */
  readonly enterpriseId: string;
  /** The login of the new organization. */
  readonly login: string;
  /** The profile name of the new organization. */
  readonly profileName: string;
} & {
  readonly [nominal]: readonly ['CreateEnterpriseOrganizationInput'];
};
export type CreateEnterpriseOrganizationPayload =
  CreateEnterpriseOrganizationPayload__entity;
export type CreateEnvironmentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The name of the environment. */
  readonly name: string;
  /** The node ID of the repository. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['CreateEnvironmentInput'];
};
export type CreateEnvironmentPayload = CreateEnvironmentPayload__entity;
export type CreateIpAllowListEntryInput = {
  /**
   * An IP address or range of addresses in CIDR notation. Ranges that cover the
   * entire address space, such as `0.0.0.0/0` or `::/0`, are not accepted for
   * organizations or enterprises.
   */
  readonly allowListValue: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Whether the IP allow list entry is active when an IP allow list is enabled. */
  readonly isActive: boolean;
  /** An optional name for the IP allow list entry. */
  readonly name: Option<string>;
  /** The ID of the owner for which to create the new IP allow list entry. */
  readonly ownerId: string;
} & {
  readonly [nominal]: readonly ['CreateIpAllowListEntryInput'];
};
export type CreateIpAllowListEntryPayload =
  CreateIpAllowListEntryPayload__entity;
export type CreateIssueFieldInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The data type of the issue field. */
  readonly dataType: IssueFieldDataType;
  /** A description of the issue field. */
  readonly description: Option<string>;
  /** The name of the issue field. */
  readonly name: string;
  /** The options for the issue field if applicable. */
  readonly options: Type6__IssueFieldSingleSelectOptionInput;
  /** The ID of the organization or user where the issue field will be created. */
  readonly ownerId: string;
  /** The visibility of the issue field. */
  readonly visibility: Option<IssueFieldVisibility>;
} & {
  readonly [nominal]: readonly ['CreateIssueFieldInput'];
};
export type CreateIssueFieldPayload = CreateIssueFieldPayload__entity;
export type CreateIssueFieldValueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The field value to create. */
  readonly issueField: IssueFieldCreateOrUpdateInput;
  /** The ID of the issue. */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['CreateIssueFieldValueInput'];
};
export type CreateIssueFieldValuePayload = CreateIssueFieldValuePayload__entity;
export type CreateIssueInput = {
  /** Configuration for assigning Copilot to this issue. */
  readonly agentAssignment: Option<AgentAssignmentInput>;
  /** The Node ID of assignees for this issue. */
  readonly assigneeIds: Type1__Option;
  /** The body for the issue description. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** An array of issue fields to set on the issue during creation */
  readonly issueFields: Option<ReadonlyArray<IssueFieldCreateOrUpdateInput>>;
  /** The name of an issue template in the repository, assigns labels and assignees from the template to the issue */
  readonly issueTemplate: Option<string>;
  /** The Node ID of the issue type for this issue */
  readonly issueTypeId: Option<string>;
  /** An array of Node IDs of labels for this issue. */
  readonly labelIds: Type1__Option;
  /** The Node ID of the milestone for this issue. */
  readonly milestoneId: Option<string>;
  /** The Node ID of the parent issue to add this new issue to */
  readonly parentIssueId: Option<string>;
  /** An array of Node IDs for projects associated with this issue. */
  readonly projectIds: Type1__Option;
  /** An array of Node IDs for Projects V2 associated with this issue. */
  readonly projectV2Ids: Type1__Option;
  /** The Node ID of the repository. */
  readonly repositoryId: string;
  /**
   * The Node ID of the planning status the issue starts in. It must be an open one
   * listed in the owner's planningStatuses. If you don't have permission to set
   * the status, it's ignored and the issue starts in Backlog. Issue statuses are
   * in public preview and subject to change. They're rolling out gradually, so
   * they might not be available in your repositories yet.
   */
  readonly statusId: Option<string>;
  /** The title for the issue. */
  readonly title: string;
} & {
  readonly [nominal]: readonly ['CreateIssueInput'];
};
export type CreateIssuePayload = CreateIssuePayload__entity;
export type CreateIssueTypeInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Color for the issue type */
  readonly color: Option<IssueTypeColor>;
  /** Description of the new issue type */
  readonly description: Option<string>;
  /** Whether or not the issue type is enabled */
  readonly isEnabled: boolean;
  /** Name of the new issue type */
  readonly name: string;
  /** The ID of the owner on which the issue type is created */
  readonly ownerId: string;
} & {
  readonly [nominal]: readonly ['CreateIssueTypeInput'];
};
export type CreateIssueTypePayload = CreateIssueTypePayload__entity;
export type CreateLabelInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** A 6 character hex code, without the leading #, identifying the color of the label. */
  readonly color: string;
  /** A brief description of the label, such as its purpose. */
  readonly description: Option<string>;
  /** The name of the label. */
  readonly name: string;
  /** The Node ID of the repository. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['CreateLabelInput'];
};
export type CreateLabelPayload = CreateLabelPayload__entity;
export type CreateLinkedBranchPayload = CreateLinkedBranchPayload__entity;
export type CreateMigrationSourceInput = {
  /** The migration source access token. */
  readonly accessToken: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The GitHub personal access token of the user importing to the target repository. */
  readonly githubPat: Option<string>;
  /** The migration source name. */
  readonly name: string;
  /** The ID of the organization that will own the migration source. */
  readonly ownerId: string;
  /** The migration source type. */
  readonly type: MigrationSourceType;
  /** The migration source URL, for example `https://github.com` or `https://monalisa.ghe.com`. */
  readonly url: Option<string>;
} & {
  readonly [nominal]: readonly ['CreateMigrationSourceInput'];
};
export type CreateMigrationSourcePayload = CreateMigrationSourcePayload__entity;
export type CreateProjectInput = {
  /** The description of project. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The name of project. */
  readonly name: string;
  /** The owner ID to create the project under. */
  readonly ownerId: string;
  /** A list of repository IDs to create as linked repositories for the project */
  readonly repositoryIds: Type1__Option;
  /** The name of the GitHub-provided template. */
  readonly template: Option<ProjectTemplate>;
} & {
  readonly [nominal]: readonly ['CreateProjectInput'];
};
export type CreateProjectPayload = CreateProjectPayload__entity;
export type CreateProjectV2FieldPayload = CreateProjectV2FieldPayload__entity;
export type CreateProjectV2Input = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The owner ID to create the project under. */
  readonly ownerId: string;
  /** The repository to link the project to. */
  readonly repositoryId: Option<string>;
  /** The team to link the project to. The team will be granted read permissions. */
  readonly teamId: Option<string>;
  /** The title of the project. */
  readonly title: string;
} & {
  readonly [nominal]: readonly ['CreateProjectV2Input'];
};
export type CreateProjectV2IssueFieldInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the IssueField to create the field for. */
  readonly issueFieldId: string;
  /** The ID of the Project to create the field in. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['CreateProjectV2IssueFieldInput'];
};
export type CreateProjectV2IssueFieldPayload =
  CreateProjectV2IssueFieldPayload__entity;
export type CreateProjectV2Payload = CreateProjectV2Payload__entity;
export type CreateProjectV2StatusUpdatePayload =
  CreateProjectV2StatusUpdatePayload__entity;
export type CreateProjectV2ViewInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The configuration for the view. */
  readonly configuration: Option<ProjectV2ViewConfigurationInput>;
  /** The layout of the view. */
  readonly layout: ProjectV2ViewLayout;
  /** The name of the view. */
  readonly name: string;
  /** The ID of the project to create a view in. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['CreateProjectV2ViewInput'];
};
export type CreateProjectV2ViewPayload = CreateProjectV2ViewPayload__entity;
export type CreatePullRequestInput = {
  /**
   * The name of the branch you want your changes pulled into. This should be an existing branch
   * on the current repository. You cannot update the base branch on a pull request to point
   * to another repository.
   */
  readonly baseRefName: string;
  /** The contents of the pull request. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Indicates whether this pull request should be a draft. */
  readonly draft: Option<boolean>;
  /**
   * The name of the branch where your changes are implemented. For cross-repository pull requests
   * in the same network, namespace `head_ref_name` with a user like this: `username:branch`.
   */
  readonly headRefName: string;
  /** The Node ID of the head repository. */
  readonly headRepositoryId: Option<string>;
  /** Indicates whether maintainers can modify the pull request. */
  readonly maintainerCanModify: Option<boolean>;
  /** The Node ID of the repository. */
  readonly repositoryId: string;
  /** The title of the pull request. */
  readonly title: string;
} & {
  readonly [nominal]: readonly ['CreatePullRequestInput'];
};
export type CreatePullRequestPayload = CreatePullRequestPayload__entity;
export type CreateRefPayload = CreateRefPayload__entity;
export type CreateRepositoryCustomPropertyInput = {
  /** The allowed values for the custom property. */
  readonly allowedValues: Type1__Option;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The default value for the custom property if the property is required. */
  readonly defaultValue: Option<string>;
  /** The description of the custom property. */
  readonly description: Option<string>;
  /** The name of the custom property. */
  readonly propertyName: string;
  /** The regex pattern that the value of the custom property must match, if the `value_type` is `string`. */
  readonly regex: Option<string>;
  /** Whether this repository custom property requires explicit values. */
  readonly requireExplicitValues: Option<boolean>;
  /** Whether the custom property is required. */
  readonly required: Option<boolean>;
  /** The global relay id of the source in which a new custom property should be created in. */
  readonly sourceId: string;
  /** The value type for the custom property. */
  readonly valueType: CustomPropertyValueType;
  /** The allowed actors who can edit the values of a custom property. */
  readonly valuesEditableBy: Option<RepositoryCustomPropertyValuesEditableBy>;
} & {
  readonly [nominal]: readonly ['CreateRepositoryCustomPropertyInput'];
};
export type CreateRepositoryCustomPropertyPayload =
  CreateRepositoryCustomPropertyPayload__entity;
export type CreateRepositoryPayload = CreateRepositoryPayload__entity;
export type CreateRepositoryRulesetPayload =
  CreateRepositoryRulesetPayload__entity;
export type CreateSponsorsListingInput = {
  /**
   * The country or region where the sponsorable's bank account is located.
   * Required if fiscalHostLogin is not specified, ignored when fiscalHostLogin is specified.
   */
  readonly billingCountryOrRegionCode: Option<SponsorsCountryOrRegionCode>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * The email address we should use to contact you about the GitHub Sponsors
   * profile being created. This will not be shared publicly. Must be a verified
   * email address already on your GitHub account. Only relevant when the
   * sponsorable is yourself. Defaults to your primary email address on file if omitted.
   */
  readonly contactEmail: Option<string>;
  /**
   * The username of the supported fiscal host's GitHub organization, if you want
   * to receive sponsorship payouts through a fiscal host rather than directly to a
   * bank account. For example, 'Open-Source-Collective' for Open Source Collective
   * or 'numfocus' for numFOCUS. Case insensitive. See https://docs.github.com/sponsors/receiving-sponsorships-through-github-sponsors/using-a-fiscal-host-to-receive-github-sponsors-payouts
   * for more information.
   */
  readonly fiscalHostLogin: Option<string>;
  /**
   * The URL for your profile page on the fiscal host's website, e.g.,
   * https://opencollective.com/babel or https://numfocus.org/project/bokeh.
   * Required if fiscalHostLogin is specified.
   */
  readonly fiscallyHostedProjectProfileUrl: Option<string>;
  /**
   * Provide an introduction to serve as the main focus that appears on your GitHub
   * Sponsors profile. It's a great opportunity to help potential sponsors learn
   * more about you, your work, and why their sponsorship is important to you.
   * GitHub-flavored Markdown is supported.
   */
  readonly fullDescription: Option<string>;
  /**
   * The country or region where the sponsorable resides. This is for tax purposes.
   * Required if the sponsorable is yourself, ignored when sponsorableLogin
   * specifies an organization.
   */
  readonly residenceCountryOrRegionCode: Option<SponsorsCountryOrRegionCode>;
  /**
   * The username of the organization to create a GitHub Sponsors profile for, if
   * desired. Defaults to creating a GitHub Sponsors profile for the authenticated
   * user if omitted.
   */
  readonly sponsorableLogin: Option<string>;
} & {
  readonly [nominal]: readonly ['CreateSponsorsListingInput'];
};
export type CreateSponsorsListingPayload = CreateSponsorsListingPayload__entity;
export type CreateSponsorsTierInput = {
  /** The value of the new tier in US dollars. Valid values: 1-12000. */
  readonly amount: number;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** A description of what this tier is, what perks sponsors might receive, what a sponsorship at this tier means for you, etc. */
  readonly description: string;
  /** Whether sponsorships using this tier should happen monthly/yearly or just once. */
  readonly isRecurring: Option<boolean>;
  /**
   * Whether to make the tier available immediately for sponsors to choose.
   * Defaults to creating a draft tier that will not be publicly visible.
   */
  readonly publish: Option<boolean>;
  /**
   * Optional ID of the private repository that sponsors at this tier should gain
   * read-only access to. Must be owned by an organization.
   */
  readonly repositoryId: Option<string>;
  /**
   * Optional name of the private repository that sponsors at this tier should gain
   * read-only access to. Must be owned by an organization. Necessary if
   * repositoryOwnerLogin is given. Will be ignored if repositoryId is given.
   */
  readonly repositoryName: Option<string>;
  /**
   * Optional login of the organization owner of the private repository that
   * sponsors at this tier should gain read-only access to. Necessary if
   * repositoryName is given. Will be ignored if repositoryId is given.
   */
  readonly repositoryOwnerLogin: Option<string>;
  /**
   * The ID of the user or organization who owns the GitHub Sponsors profile.
   * Defaults to the current user if omitted and sponsorableLogin is not given.
   */
  readonly sponsorableId: Option<string>;
  /**
   * The username of the user or organization who owns the GitHub Sponsors profile.
   * Defaults to the current user if omitted and sponsorableId is not given.
   */
  readonly sponsorableLogin: Option<string>;
  /** Optional message new sponsors at this tier will receive. */
  readonly welcomeMessage: Option<string>;
} & {
  readonly [nominal]: readonly ['CreateSponsorsTierInput'];
};
export type CreateSponsorsTierPayload = CreateSponsorsTierPayload__entity;
export type CreateSponsorshipInput = {
  /** The amount to pay to the sponsorable in US dollars. Required if a tierId is not specified. Valid values: 1-12000. */
  readonly amount: Option<number>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Whether the sponsorship should happen monthly/yearly or just this one time. Required if a tierId is not specified. */
  readonly isRecurring: Option<boolean>;
  /**
   * Specify whether others should be able to see that the sponsor is sponsoring
   * the sponsorable. Public visibility still does not reveal which tier is used.
   */
  readonly privacyLevel: Option<SponsorshipPrivacy>;
  /** Whether the sponsor should receive email updates from the sponsorable. */
  readonly receiveEmails: Option<boolean>;
  /**
   * The ID of the user or organization who is acting as the sponsor, paying for
   * the sponsorship. Required if sponsorLogin is not given.
   */
  readonly sponsorId: Option<string>;
  /**
   * The username of the user or organization who is acting as the sponsor, paying
   * for the sponsorship. Required if sponsorId is not given.
   */
  readonly sponsorLogin: Option<string>;
  /** The ID of the user or organization who is receiving the sponsorship. Required if sponsorableLogin is not given. */
  readonly sponsorableId: Option<string>;
  /** The username of the user or organization who is receiving the sponsorship. Required if sponsorableId is not given. */
  readonly sponsorableLogin: Option<string>;
  /** The ID of one of sponsorable's existing tiers to sponsor at. Required if amount is not specified. */
  readonly tierId: Option<string>;
} & {
  readonly [nominal]: readonly ['CreateSponsorshipInput'];
};
export type CreateSponsorshipPayload = CreateSponsorshipPayload__entity;
export type CreateSponsorshipsInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * Specify whether others should be able to see that the sponsor is sponsoring
   * the sponsorables. Public visibility still does not reveal the dollar value of
   * the sponsorship.
   */
  readonly privacyLevel: Option<SponsorshipPrivacy>;
  /** Whether the sponsor should receive email updates from the sponsorables. */
  readonly receiveEmails: Option<boolean>;
  /**
   * Whether the sponsorships created should continue each billing cycle for the
   * sponsor (monthly or annually), versus lasting only a single month. Defaults to
   * one-time sponsorships.
   */
  readonly recurring: Option<boolean>;
  /** The username of the user or organization who is acting as the sponsor, paying for the sponsorships. */
  readonly sponsorLogin: string;
  /** The list of maintainers to sponsor and for how much apiece. */
  readonly sponsorships: ReadonlyArray<BulkSponsorship>;
} & {
  readonly [nominal]: readonly ['CreateSponsorshipsInput'];
};
export type CreateSponsorshipsPayload = CreateSponsorshipsPayload__entity;
export type CreateUserListInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** A description of the list */
  readonly description: Option<string>;
  /** Whether or not the list is private */
  readonly isPrivate: Option<boolean>;
  /** The name of the new list */
  readonly name: string;
} & {
  readonly [nominal]: readonly ['CreateUserListInput'];
};
export type CreateUserListPayload = CreateUserListPayload__entity;
export type CreatedCommitContribution = CreatedCommitContribution__entity;
export type CreatedCommitContributionConnection =
  CreatedCommitContributionConnection__entity;
export type CreatedCommitContributionEdge =
  CreatedCommitContributionEdge__entity;
export type CreatedIssueContribution = CreatedIssueContribution__entity;
export type CreatedIssueContributionConnection =
  CreatedIssueContributionConnection__entity;
export type CreatedIssueContributionEdge = CreatedIssueContributionEdge__entity;
export type CreatedPullRequestContribution =
  CreatedPullRequestContribution__entity;
export type CreatedPullRequestContributionConnection =
  CreatedPullRequestContributionConnection__entity;
export type CreatedPullRequestContributionEdge =
  CreatedPullRequestContributionEdge__entity;
export type CreatedPullRequestReviewContribution =
  CreatedPullRequestReviewContribution__entity;
export type CreatedPullRequestReviewContributionConnection =
  CreatedPullRequestReviewContributionConnection__entity;
export type CreatedPullRequestReviewContributionEdge =
  CreatedPullRequestReviewContributionEdge__entity;
export type CreatedRepositoryContribution =
  CreatedRepositoryContribution__entity;
export type CreatedRepositoryContributionConnection =
  CreatedRepositoryContributionConnection__entity;
export type CreatedRepositoryContributionEdge =
  CreatedRepositoryContributionEdge__entity;
export type CrossReferencedEvent = {
  /** The Node ID of the CrossReferencedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CrossReferencedEvent'];
};
export type CustomPropertyValueType = {
  readonly kind: 'CustomPropertyValueType.MULTI_SELECT';
  readonly value: null;
} | {
  readonly kind: 'CustomPropertyValueType.SINGLE_SELECT';
  readonly value: null;
} | {
  readonly kind: 'CustomPropertyValueType.STRING';
  readonly value: null;
} | {
  readonly kind: 'CustomPropertyValueType.TRUE_FALSE';
  readonly value: null;
} | {
  readonly kind: 'CustomPropertyValueType.URL';
  readonly value: null;
};
export type CvssSeverities = CvssSeverities__entity;
export type DeclineTopicSuggestionInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * The name of the suggested topic.
   *
   * **Upcoming Change on 2024-04-01 UTC**
   * **Description:** `name` will be removed.
   * **Reason:** Suggested topics are no longer supported
   */
  readonly name: Option<string>;
  /**
   * The reason why the suggested topic is declined.
   *
   * **Upcoming Change on 2024-04-01 UTC**
   * **Description:** `reason` will be removed.
   * **Reason:** Suggested topics are no longer supported
   */
  readonly reason: Option<TopicSuggestionDeclineReason>;
  /**
   * The Node ID of the repository.
   *
   * **Upcoming Change on 2024-04-01 UTC**
   * **Description:** `repositoryId` will be removed.
   * **Reason:** Suggested topics are no longer supported
   */
  readonly repositoryId: Option<string>;
} & {
  readonly [nominal]: readonly ['DeclineTopicSuggestionInput'];
};
export type DeclineTopicSuggestionPayload =
  DeclineTopicSuggestionPayload__entity;
export type DefaultRepositoryPermissionField = {
  readonly kind: 'DefaultRepositoryPermissionField.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'DefaultRepositoryPermissionField.NONE';
  readonly value: null;
} | {
  readonly kind: 'DefaultRepositoryPermissionField.READ';
  readonly value: null;
} | {
  readonly kind: 'DefaultRepositoryPermissionField.WRITE';
  readonly value: null;
};
export type DeleteBranchProtectionRuleInput = {
  /** The global relay id of the branch protection rule to be deleted. */
  readonly branchProtectionRuleId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
} & {
  readonly [nominal]: readonly ['DeleteBranchProtectionRuleInput'];
};
export type DeleteBranchProtectionRulePayload =
  DeleteBranchProtectionRulePayload__entity;
export type DeleteDeploymentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the deployment to be deleted. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeleteDeploymentInput'];
};
export type DeleteDeploymentPayload = DeleteDeploymentPayload__entity;
export type DeleteDiscussionCommentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node id of the discussion comment to delete. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeleteDiscussionCommentInput'];
};
export type DeleteDiscussionCommentPayload =
  DeleteDiscussionCommentPayload__entity;
export type DeleteDiscussionInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the discussion to delete. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeleteDiscussionInput'];
};
export type DeleteDiscussionPayload = DeleteDiscussionPayload__entity;
export type DeleteEnvironmentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the environment to be deleted. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeleteEnvironmentInput'];
};
export type DeleteEnvironmentPayload = DeleteEnvironmentPayload__entity;
export type DeleteIpAllowListEntryInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the IP allow list entry to delete. */
  readonly ipAllowListEntryId: string;
} & {
  readonly [nominal]: readonly ['DeleteIpAllowListEntryInput'];
};
export type DeleteIpAllowListEntryPayload =
  DeleteIpAllowListEntryPayload__entity;
export type DeleteIssueCommentInput = Type7__Option & {
  readonly [nominal]: readonly ['DeleteIssueCommentInput'];
};
export type DeleteIssueCommentPayload = DeleteIssueCommentPayload__entity;
export type DeleteIssueFieldInput = Type8__Option & {
  readonly [nominal]: readonly ['DeleteIssueFieldInput'];
};
export type DeleteIssueFieldPayload = DeleteIssueFieldPayload__entity;
export type DeleteIssueFieldValueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the field to delete. */
  readonly fieldId: string;
  /** The ID of the issue. */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['DeleteIssueFieldValueInput'];
};
export type DeleteIssueFieldValuePayload = DeleteIssueFieldValuePayload__entity;
export type DeleteIssueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue to delete. */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['DeleteIssueInput'];
};
export type DeleteIssuePayload = DeleteIssuePayload__entity;
export type DeleteIssueTypeInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue type to delete */
  readonly issueTypeId: string;
} & {
  readonly [nominal]: readonly ['DeleteIssueTypeInput'];
};
export type DeleteIssueTypePayload = DeleteIssueTypePayload__entity;
export type DeleteLabelInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the label to be deleted. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeleteLabelInput'];
};
export type DeleteLabelPayload = DeleteLabelPayload__entity;
export type DeleteLinkedBranchInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the linked branch */
  readonly linkedBranchId: string;
} & {
  readonly [nominal]: readonly ['DeleteLinkedBranchInput'];
};
export type DeleteLinkedBranchPayload = DeleteLinkedBranchPayload__entity;
export type DeletePackageVersionInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the package version to be deleted. */
  readonly packageVersionId: string;
} & {
  readonly [nominal]: readonly ['DeletePackageVersionInput'];
};
export type DeletePackageVersionPayload = DeletePackageVersionPayload__entity;
export type DeleteProjectCardInput = {
  /** The id of the card to delete. */
  readonly cardId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
} & {
  readonly [nominal]: readonly ['DeleteProjectCardInput'];
};
export type DeleteProjectCardPayload = DeleteProjectCardPayload__entity;
export type DeleteProjectColumnInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the column to delete. */
  readonly columnId: string;
} & {
  readonly [nominal]: readonly ['DeleteProjectColumnInput'];
};
export type DeleteProjectColumnPayload = DeleteProjectColumnPayload__entity;
export type DeleteProjectInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Project ID to update. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['DeleteProjectInput'];
};
export type DeleteProjectPayload = DeleteProjectPayload__entity;
export type DeleteProjectV2FieldInput = Type8__Option & {
  readonly [nominal]: readonly ['DeleteProjectV2FieldInput'];
};
export type DeleteProjectV2FieldPayload = DeleteProjectV2FieldPayload__entity;
export type DeleteProjectV2Input = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Project to delete. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['DeleteProjectV2Input'];
};
export type DeleteProjectV2ItemInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the item to be removed. */
  readonly itemId: string;
  /** The ID of the Project from which the item should be removed. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['DeleteProjectV2ItemInput'];
};
export type DeleteProjectV2ItemPayload = DeleteProjectV2ItemPayload__entity;
export type DeleteProjectV2Payload = DeleteProjectV2Payload__entity;
export type DeleteProjectV2StatusUpdateInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the status update to be removed. */
  readonly statusUpdateId: string;
} & {
  readonly [nominal]: readonly ['DeleteProjectV2StatusUpdateInput'];
};
export type DeleteProjectV2StatusUpdatePayload =
  DeleteProjectV2StatusUpdatePayload__entity;
export type DeleteProjectV2ViewInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the view to delete. */
  readonly viewId: string;
} & {
  readonly [nominal]: readonly ['DeleteProjectV2ViewInput'];
};
export type DeleteProjectV2ViewPayload = DeleteProjectV2ViewPayload__entity;
export type DeleteProjectV2WorkflowInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the workflow to be removed. */
  readonly workflowId: string;
} & {
  readonly [nominal]: readonly ['DeleteProjectV2WorkflowInput'];
};
export type DeleteProjectV2WorkflowPayload =
  DeleteProjectV2WorkflowPayload__entity;
export type DeletePullRequestReviewCommentInput = Type7__Option & {
  readonly [nominal]: readonly ['DeletePullRequestReviewCommentInput'];
};
export type DeletePullRequestReviewCommentPayload =
  DeletePullRequestReviewCommentPayload__entity;
export type DeletePullRequestReviewInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pull request review to delete. */
  readonly pullRequestReviewId: string;
} & {
  readonly [nominal]: readonly ['DeletePullRequestReviewInput'];
};
export type DeletePullRequestReviewPayload =
  DeletePullRequestReviewPayload__entity;
export type DeleteRefInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the Ref to be deleted. */
  readonly refId: string;
} & {
  readonly [nominal]: readonly ['DeleteRefInput'];
};
export type DeleteRefPayload = DeleteRefPayload__entity;
export type DeleteRepositoryCustomPropertyInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The global relay id of the custom property to be deleted. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeleteRepositoryCustomPropertyInput'];
};
export type DeleteRepositoryCustomPropertyPayload =
  DeleteRepositoryCustomPropertyPayload__entity;
export type DeleteRepositoryRulesetInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The global relay id of the repository ruleset to be deleted. */
  readonly repositoryRulesetId: string;
} & {
  readonly [nominal]: readonly ['DeleteRepositoryRulesetInput'];
};
export type DeleteRepositoryRulesetPayload =
  DeleteRepositoryRulesetPayload__entity;
export type DeleteUserListInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the list to delete. */
  readonly listId: string;
} & {
  readonly [nominal]: readonly ['DeleteUserListInput'];
};
export type DeleteUserListPayload = DeleteUserListPayload__entity;
export type DeleteVerifiableDomainInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the verifiable domain to delete. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeleteVerifiableDomainInput'];
};
export type DeleteVerifiableDomainPayload =
  DeleteVerifiableDomainPayload__entity;
export type DemilestonedEvent = {
  /** The Node ID of the DemilestonedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DemilestonedEvent'];
};
export type DependabotUpdate = DependabotUpdate__entity;
export type DependabotUpdateError = DependabotUpdateError__entity;
export type DependencyGraphDependency = DependencyGraphDependency__entity;
export type DependencyGraphDependencyConnection =
  DependencyGraphDependencyConnection__entity;
export type DependencyGraphDependencyEdge =
  DependencyGraphDependencyEdge__entity;
export type DependencyGraphEcosystem = {
  readonly kind: 'DependencyGraphEcosystem.ACTIONS';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.COMPOSER';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.GO';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.MAVEN';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.NPM';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.NUGET';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.PIP';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.PUB';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.RUBYGEMS';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.RUST';
  readonly value: null;
} | {
  readonly kind: 'DependencyGraphEcosystem.SWIFT';
  readonly value: null;
};
export type DependencyGraphManifest = {
  /** The Node ID of the DependencyGraphManifest object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DependencyGraphManifest'];
};
export type DependencyGraphManifestConnection =
  DependencyGraphManifestConnection__entity;
export type DependencyGraphManifestEdge = DependencyGraphManifestEdge__entity;
export type DeployKey = {
  /** The Node ID of the DeployKey object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeployKey'];
};
export type DeployKeyConnection = DeployKeyConnection__entity;
export type DeployKeyEdge = DeployKeyEdge__entity;
export type DeployedEvent = {
  /** The Node ID of the DeployedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeployedEvent'];
};
export type Deployment = {
  /** The Node ID of the Deployment object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Deployment'];
};
export type DeploymentConnection = DeploymentConnection__entity;
export type DeploymentEdge = DeploymentEdge__entity;
export type DeploymentEnvironmentChangedEvent = {
  /** The Node ID of the DeploymentEnvironmentChangedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeploymentEnvironmentChangedEvent'];
};
export type DeploymentOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order deployments by. */
  readonly field: DeploymentOrderField;
} & {
  readonly [nominal]: readonly ['DeploymentOrder'];
};
export type DeploymentOrderField = {
  readonly kind: 'DeploymentOrderField.CREATED_AT';
  readonly value: null;
};
export type DeploymentProtectionRule = DeploymentProtectionRule__entity;
export type DeploymentProtectionRuleConnection =
  DeploymentProtectionRuleConnection__entity;
export type DeploymentProtectionRuleEdge = DeploymentProtectionRuleEdge__entity;
export type DeploymentProtectionRuleType = {
  readonly kind: 'DeploymentProtectionRuleType.BRANCH_POLICY';
  readonly value: null;
} | {
  readonly kind: 'DeploymentProtectionRuleType.REQUIRED_REVIEWERS';
  readonly value: null;
} | {
  readonly kind: 'DeploymentProtectionRuleType.WAIT_TIMER';
  readonly value: null;
};
export type DeploymentRequest = DeploymentRequest__entity;
export type DeploymentRequestConnection = DeploymentRequestConnection__entity;
export type DeploymentRequestEdge = DeploymentRequestEdge__entity;
export type DeploymentReview = {
  /** The Node ID of the DeploymentReview object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeploymentReview'];
};
export type DeploymentReviewConnection = DeploymentReviewConnection__entity;
export type DeploymentReviewEdge = DeploymentReviewEdge__entity;
export type DeploymentReviewState = {
  readonly kind: 'DeploymentReviewState.APPROVED';
  readonly value: null;
} | {
  readonly kind: 'DeploymentReviewState.REJECTED';
  readonly value: null;
};
export type DeploymentReviewerConnection = DeploymentReviewerConnection__entity;
export type DeploymentReviewerEdge = DeploymentReviewerEdge__entity;
export type DeploymentState = {
  readonly kind: 'DeploymentState.ABANDONED';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.ACTIVE';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.DESTROYED';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.ERROR';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.FAILURE';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.INACTIVE';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.IN_PROGRESS';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.PENDING';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.QUEUED';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.SUCCESS';
  readonly value: null;
} | {
  readonly kind: 'DeploymentState.WAITING';
  readonly value: null;
};
export type DeploymentStatus = {
  /** The Node ID of the DeploymentStatus object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DeploymentStatus'];
};
export type DeploymentStatusConnection = DeploymentStatusConnection__entity;
export type DeploymentStatusEdge = DeploymentStatusEdge__entity;
export type DeploymentStatusState = {
  readonly kind: 'DeploymentStatusState.ERROR';
  readonly value: null;
} | {
  readonly kind: 'DeploymentStatusState.FAILURE';
  readonly value: null;
} | {
  readonly kind: 'DeploymentStatusState.INACTIVE';
  readonly value: null;
} | {
  readonly kind: 'DeploymentStatusState.IN_PROGRESS';
  readonly value: null;
} | {
  readonly kind: 'DeploymentStatusState.PENDING';
  readonly value: null;
} | {
  readonly kind: 'DeploymentStatusState.QUEUED';
  readonly value: null;
} | {
  readonly kind: 'DeploymentStatusState.SUCCESS';
  readonly value: null;
} | {
  readonly kind: 'DeploymentStatusState.WAITING';
  readonly value: null;
};
export type DequeuePullRequestInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the pull request to be dequeued. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DequeuePullRequestInput'];
};
export type DequeuePullRequestPayload = DequeuePullRequestPayload__entity;
export type DiffSide = {
  readonly kind: 'DiffSide.LEFT';
  readonly value: null;
} | {
  readonly kind: 'DiffSide.RIGHT';
  readonly value: null;
};
export type DisablePullRequestAutoMergeInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * Disable the stack auto-merge request covering this pull request. This disables
   * auto-merge for all pull requests covered by that request.
   */
  readonly includeStack: Option<boolean>;
  /** ID of the pull request to disable auto merge on. */
  readonly pullRequestId: string;
} & {
  readonly [nominal]: readonly ['DisablePullRequestAutoMergeInput'];
};
export type DisablePullRequestAutoMergePayload =
  DisablePullRequestAutoMergePayload__entity;
export type DisconnectedEvent = {
  /** The Node ID of the DisconnectedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DisconnectedEvent'];
};
export type Discussion = {
  /** The Node ID of the Discussion object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Discussion'];
};
export type DiscussionCategory = {
  /** The Node ID of the DiscussionCategory object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DiscussionCategory'];
};
export type DiscussionCategoryConnection = DiscussionCategoryConnection__entity;
export type DiscussionCategoryEdge = DiscussionCategoryEdge__entity;
export type DiscussionCloseReason = {
  readonly kind: 'DiscussionCloseReason.DUPLICATE';
  readonly value: null;
} | {
  readonly kind: 'DiscussionCloseReason.OUTDATED';
  readonly value: null;
} | {
  readonly kind: 'DiscussionCloseReason.RESOLVED';
  readonly value: null;
};
export type DiscussionComment = {
  /** The Node ID of the DiscussionComment object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DiscussionComment'];
};
export type DiscussionCommentConnection = DiscussionCommentConnection__entity;
export type DiscussionCommentEdge = DiscussionCommentEdge__entity;
export type DiscussionConnection = DiscussionConnection__entity;
export type DiscussionEdge = DiscussionEdge__entity;
export type DiscussionOrder = {
  /** The direction in which to order discussions by the specified field. */
  readonly direction: OrderDirection;
  /** The field by which to order discussions. */
  readonly field: DiscussionOrderField;
} & {
  readonly [nominal]: readonly ['DiscussionOrder'];
};
export type DiscussionOrderField = {
  readonly kind: 'DiscussionOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'DiscussionOrderField.UPDATED_AT';
  readonly value: null;
};
export type DiscussionPoll = {
  /** The Node ID of the DiscussionPoll object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DiscussionPoll'];
};
export type DiscussionPollOption = {
  /** The Node ID of the DiscussionPollOption object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DiscussionPollOption'];
};
export type DiscussionPollOptionConnection =
  DiscussionPollOptionConnection__entity;
export type DiscussionPollOptionEdge = DiscussionPollOptionEdge__entity;
export type DiscussionPollOptionOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order poll options by. */
  readonly field: DiscussionPollOptionOrderField;
} & {
  readonly [nominal]: readonly ['DiscussionPollOptionOrder'];
};
export type DiscussionPollOptionOrderField = {
  readonly kind: 'DiscussionPollOptionOrderField.AUTHORED_ORDER';
  readonly value: null;
} | {
  readonly kind: 'DiscussionPollOptionOrderField.VOTE_COUNT';
  readonly value: null;
};
export type DiscussionState = {
  readonly kind: 'DiscussionState.CLOSED';
  readonly value: null;
} | {
  readonly kind: 'DiscussionState.OPEN';
  readonly value: null;
};
export type DiscussionStateReason = {
  readonly kind: 'DiscussionStateReason.DUPLICATE';
  readonly value: null;
} | {
  readonly kind: 'DiscussionStateReason.OUTDATED';
  readonly value: null;
} | {
  readonly kind: 'DiscussionStateReason.REOPENED';
  readonly value: null;
} | {
  readonly kind: 'DiscussionStateReason.RESOLVED';
  readonly value: null;
};
export type DismissPullRequestReviewInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The contents of the pull request review dismissal message. */
  readonly message: string;
  /** The Node ID of the pull request review to modify. */
  readonly pullRequestReviewId: string;
} & {
  readonly [nominal]: readonly ['DismissPullRequestReviewInput'];
};
export type DismissPullRequestReviewPayload =
  DismissPullRequestReviewPayload__entity;
export type DismissReason = {
  readonly kind: 'DismissReason.FIX_STARTED';
  readonly value: null;
} | {
  readonly kind: 'DismissReason.INACCURATE';
  readonly value: null;
} | {
  readonly kind: 'DismissReason.NOT_USED';
  readonly value: null;
} | {
  readonly kind: 'DismissReason.NO_BANDWIDTH';
  readonly value: null;
} | {
  readonly kind: 'DismissReason.TOLERABLE_RISK';
  readonly value: null;
};
export type DismissRepositoryVulnerabilityAlertInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The reason the Dependabot alert is being dismissed. */
  readonly dismissReason: DismissReason;
  /** The Dependabot alert ID to dismiss. */
  readonly repositoryVulnerabilityAlertId: string;
} & {
  readonly [nominal]: readonly ['DismissRepositoryVulnerabilityAlertInput'];
};
export type DismissRepositoryVulnerabilityAlertPayload =
  DismissRepositoryVulnerabilityAlertPayload__entity;
export type DismissalRestriction = DismissalRestriction__entity;
export type DismissalRestrictionInput = {
  /** Specify people, teams, or apps allowed to dismiss pull request reviews. */
  readonly allowedActors: Type1__Option;
  /** Whether to restrict review dismissal to specific actors. */
  readonly enabled: boolean;
} & {
  readonly [nominal]: readonly ['DismissalRestrictionInput'];
};
export type DraftIssue = {
  /** The Node ID of the DraftIssue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['DraftIssue'];
};
export type DraftPullRequestReviewComment = {
  /** Body of the comment to leave. */
  readonly body: string;
  /** Path to the file being commented on. */
  readonly path: string;
  /** Position in the file to leave a comment on. */
  readonly position: number;
} & {
  readonly [nominal]: readonly ['DraftPullRequestReviewComment'];
};
export type DraftPullRequestReviewThread = {
  /** Body of the comment to leave. */
  readonly body: string;
  /**
   * The line of the blob to which the thread refers. The end of the line range for
   * multi-line comments. Required if not using positioning.
   */
  readonly line: Option<number>;
  /** Path to the file being commented on. Required if not using positioning. */
  readonly path: Option<string>;
  /** The side of the diff on which the line resides. For multi-line comments, this is the side for the end of the line range. */
  readonly side: Option<DiffSide>;
  /** The first line of the range to which the comment refers. */
  readonly startLine: Option<number>;
  /** The side of the diff on which the start line resides. */
  readonly startSide: Option<DiffSide>;
} & {
  readonly [nominal]: readonly ['DraftPullRequestReviewThread'];
};
export type EPSS = EPSS__entity;
export type EnablePullRequestAutoMergePayload =
  EnablePullRequestAutoMergePayload__entity;
export type EnqueuePullRequestPayload = EnqueuePullRequestPayload__entity;
export type Enterprise = {
  /** The Node ID of the Enterprise object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Enterprise'];
};
export type EnterpriseAdministratorConnection =
  EnterpriseAdministratorConnection__entity;
export type EnterpriseAdministratorEdge = EnterpriseAdministratorEdge__entity;
export type EnterpriseAdministratorInvitation = {
  /** The Node ID of the EnterpriseAdministratorInvitation object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseAdministratorInvitation'];
};
export type EnterpriseAdministratorInvitationConnection =
  EnterpriseAdministratorInvitationConnection__entity;
export type EnterpriseAdministratorInvitationEdge =
  EnterpriseAdministratorInvitationEdge__entity;
export type EnterpriseAdministratorInvitationOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order enterprise administrator invitations by. */
  readonly field: EnterpriseAdministratorInvitationOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseAdministratorInvitationOrder'];
};
export type EnterpriseAdministratorInvitationOrderField = {
  readonly kind: 'EnterpriseAdministratorInvitationOrderField.CREATED_AT';
  readonly value: null;
};
export type EnterpriseAdministratorRole = {
  readonly kind: 'EnterpriseAdministratorRole.BILLING_MANAGER';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseAdministratorRole.OWNER';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseAdministratorRole.UNAFFILIATED';
  readonly value: null;
};
export type EnterpriseAllowPrivateRepositoryForkingPolicyValue = {
  readonly kind:
    'EnterpriseAllowPrivateRepositoryForkingPolicyValue.ENTERPRISE_ORGANIZATIONS';
  readonly value: null;
} | {
  readonly kind:
    'EnterpriseAllowPrivateRepositoryForkingPolicyValue.ENTERPRISE_ORGANIZATIONS_USER_ACCOUNTS';
  readonly value: null;
} | {
  readonly kind:
    'EnterpriseAllowPrivateRepositoryForkingPolicyValue.EVERYWHERE';
  readonly value: null;
} | {
  readonly kind:
    'EnterpriseAllowPrivateRepositoryForkingPolicyValue.SAME_ORGANIZATION';
  readonly value: null;
} | {
  readonly kind:
    'EnterpriseAllowPrivateRepositoryForkingPolicyValue.SAME_ORGANIZATION_USER_ACCOUNTS';
  readonly value: null;
} | {
  readonly kind:
    'EnterpriseAllowPrivateRepositoryForkingPolicyValue.USER_ACCOUNTS';
  readonly value: null;
};
export type EnterpriseBillingInfo = EnterpriseBillingInfo__entity;
export type EnterpriseConnection = EnterpriseConnection__entity;
export type EnterpriseCopilotCodeReviewPolicy =
  EnterpriseCopilotCodeReviewPolicy__entity;
export type EnterpriseCopilotCodeReviewPolicyState = {
  readonly kind:
    'EnterpriseCopilotCodeReviewPolicyState.CONFIGURED_BY_ORGANIZATION_ADMINS';
  readonly value: null;
} | {
  readonly kind:
    'EnterpriseCopilotCodeReviewPolicyState.DISABLED_FOR_ALL_ORGANIZATIONS';
  readonly value: null;
} | {
  readonly kind:
    'EnterpriseCopilotCodeReviewPolicyState.ENABLED_FOR_ALL_ORGANIZATIONS';
  readonly value: null;
};
export type EnterpriseDefaultRepositoryPermissionSettingValue = {
  readonly kind: 'EnterpriseDefaultRepositoryPermissionSettingValue.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseDefaultRepositoryPermissionSettingValue.NONE';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseDefaultRepositoryPermissionSettingValue.NO_POLICY';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseDefaultRepositoryPermissionSettingValue.READ';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseDefaultRepositoryPermissionSettingValue.WRITE';
  readonly value: null;
};
export type EnterpriseDisallowedMethodsSettingValue = {
  readonly kind: 'EnterpriseDisallowedMethodsSettingValue.INSECURE';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseDisallowedMethodsSettingValue.NO_POLICY';
  readonly value: null;
};
export type EnterpriseEdge = EnterpriseEdge__entity;
export type EnterpriseEnabledDisabledSettingValue = {
  readonly kind: 'EnterpriseEnabledDisabledSettingValue.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseEnabledDisabledSettingValue.ENABLED';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseEnabledDisabledSettingValue.NO_POLICY';
  readonly value: null;
};
export type EnterpriseEnabledSettingValue = {
  readonly kind: 'EnterpriseEnabledSettingValue.ENABLED';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseEnabledSettingValue.NO_POLICY';
  readonly value: null;
};
export type EnterpriseFailedInvitationConnection =
  EnterpriseFailedInvitationConnection__entity;
export type EnterpriseFailedInvitationEdge =
  EnterpriseFailedInvitationEdge__entity;
export type EnterpriseIdentityProvider = {
  /** The Node ID of the EnterpriseIdentityProvider object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseIdentityProvider'];
};
export type EnterpriseMemberConnection = EnterpriseMemberConnection__entity;
export type EnterpriseMemberEdge = EnterpriseMemberEdge__entity;
export type EnterpriseMemberInvitation = {
  /** The Node ID of the EnterpriseMemberInvitation object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseMemberInvitation'];
};
export type EnterpriseMemberInvitationConnection =
  EnterpriseMemberInvitationConnection__entity;
export type EnterpriseMemberInvitationEdge =
  EnterpriseMemberInvitationEdge__entity;
export type EnterpriseMemberInvitationOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order enterprise member invitations by. */
  readonly field: EnterpriseMemberInvitationOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseMemberInvitationOrder'];
};
export type EnterpriseMemberInvitationOrderField = {
  readonly kind: 'EnterpriseMemberInvitationOrderField.CREATED_AT';
  readonly value: null;
};
export type EnterpriseMemberOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order enterprise members by. */
  readonly field: EnterpriseMemberOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseMemberOrder'];
};
export type EnterpriseMemberOrderField = {
  readonly kind: 'EnterpriseMemberOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseMemberOrderField.LOGIN';
  readonly value: null;
};
export type EnterpriseMembersCanCreateRepositoriesSettingValue = {
  readonly kind: 'EnterpriseMembersCanCreateRepositoriesSettingValue.ALL';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseMembersCanCreateRepositoriesSettingValue.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseMembersCanCreateRepositoriesSettingValue.NO_POLICY';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseMembersCanCreateRepositoriesSettingValue.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseMembersCanCreateRepositoriesSettingValue.PUBLIC';
  readonly value: null;
};
export type EnterpriseMembersCanMakePurchasesSettingValue = {
  readonly kind: 'EnterpriseMembersCanMakePurchasesSettingValue.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseMembersCanMakePurchasesSettingValue.ENABLED';
  readonly value: null;
};
export type EnterpriseMembershipType = {
  readonly kind: 'EnterpriseMembershipType.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseMembershipType.ALL';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseMembershipType.BILLING_MANAGER';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseMembershipType.ORG_MEMBERSHIP';
  readonly value: null;
};
export type EnterpriseOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order enterprises by. */
  readonly field: EnterpriseOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseOrder'];
};
export type EnterpriseOrderField = {
  readonly kind: 'EnterpriseOrderField.NAME';
  readonly value: null;
};
export type EnterpriseOrganizationMembershipConnection =
  EnterpriseOrganizationMembershipConnection__entity;
export type EnterpriseOrganizationMembershipEdge =
  EnterpriseOrganizationMembershipEdge__entity;
export type EnterpriseOutsideCollaboratorConnection =
  EnterpriseOutsideCollaboratorConnection__entity;
export type EnterpriseOutsideCollaboratorEdge =
  EnterpriseOutsideCollaboratorEdge__entity;
export type EnterpriseOwnerInfo = EnterpriseOwnerInfo__entity;
export type EnterprisePendingMemberInvitationConnection =
  EnterprisePendingMemberInvitationConnection__entity;
export type EnterprisePendingMemberInvitationEdge =
  EnterprisePendingMemberInvitationEdge__entity;
export type EnterpriseRepositoryInfo = {
  /** The Node ID of the EnterpriseRepositoryInfo object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseRepositoryInfo'];
};
export type EnterpriseRepositoryInfoConnection =
  EnterpriseRepositoryInfoConnection__entity;
export type EnterpriseRepositoryInfoEdge = EnterpriseRepositoryInfoEdge__entity;
export type EnterpriseServerInstallation = {
  /** The Node ID of the EnterpriseServerInstallation object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseServerInstallation'];
};
export type EnterpriseServerInstallationConnection =
  EnterpriseServerInstallationConnection__entity;
export type EnterpriseServerInstallationEdge =
  EnterpriseServerInstallationEdge__entity;
export type EnterpriseServerInstallationMembershipConnection =
  EnterpriseServerInstallationMembershipConnection__entity;
export type EnterpriseServerInstallationMembershipEdge =
  EnterpriseServerInstallationMembershipEdge__entity;
export type EnterpriseServerInstallationOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order Enterprise Server installations by. */
  readonly field: EnterpriseServerInstallationOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseServerInstallationOrder'];
};
export type EnterpriseServerInstallationOrderField = {
  readonly kind: 'EnterpriseServerInstallationOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseServerInstallationOrderField.CUSTOMER_NAME';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseServerInstallationOrderField.HOST_NAME';
  readonly value: null;
};
export type EnterpriseServerUserAccount = {
  /** The Node ID of the EnterpriseServerUserAccount object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseServerUserAccount'];
};
export type EnterpriseServerUserAccountConnection =
  EnterpriseServerUserAccountConnection__entity;
export type EnterpriseServerUserAccountEdge =
  EnterpriseServerUserAccountEdge__entity;
export type EnterpriseServerUserAccountEmail = {
  /** The Node ID of the EnterpriseServerUserAccountEmail object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseServerUserAccountEmail'];
};
export type EnterpriseServerUserAccountEmailConnection =
  EnterpriseServerUserAccountEmailConnection__entity;
export type EnterpriseServerUserAccountEmailEdge =
  EnterpriseServerUserAccountEmailEdge__entity;
export type EnterpriseServerUserAccountEmailOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order emails by. */
  readonly field: EnterpriseServerUserAccountEmailOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseServerUserAccountEmailOrder'];
};
export type EnterpriseServerUserAccountEmailOrderField = {
  readonly kind: 'EnterpriseServerUserAccountEmailOrderField.EMAIL';
  readonly value: null;
};
export type EnterpriseServerUserAccountOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order user accounts by. */
  readonly field: EnterpriseServerUserAccountOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseServerUserAccountOrder'];
};
export type EnterpriseServerUserAccountOrderField = {
  readonly kind: 'EnterpriseServerUserAccountOrderField.LOGIN';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseServerUserAccountOrderField.REMOTE_CREATED_AT';
  readonly value: null;
};
export type EnterpriseServerUserAccountsUpload = {
  /** The Node ID of the EnterpriseServerUserAccountsUpload object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseServerUserAccountsUpload'];
};
export type EnterpriseServerUserAccountsUploadConnection =
  EnterpriseServerUserAccountsUploadConnection__entity;
export type EnterpriseServerUserAccountsUploadEdge =
  EnterpriseServerUserAccountsUploadEdge__entity;
export type EnterpriseServerUserAccountsUploadOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order user accounts uploads by. */
  readonly field: EnterpriseServerUserAccountsUploadOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseServerUserAccountsUploadOrder'];
};
export type EnterpriseServerUserAccountsUploadOrderField = {
  readonly kind: 'EnterpriseServerUserAccountsUploadOrderField.CREATED_AT';
  readonly value: null;
};
export type EnterpriseServerUserAccountsUploadSyncState = {
  readonly kind: 'EnterpriseServerUserAccountsUploadSyncState.FAILURE';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseServerUserAccountsUploadSyncState.PENDING';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseServerUserAccountsUploadSyncState.SUCCESS';
  readonly value: null;
};
export type EnterpriseTeam = {
  /** The Node ID of the EnterpriseTeam object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseTeam'];
};
export type EnterpriseTeamAssignedOrganizationConnection =
  EnterpriseTeamAssignedOrganizationConnection__entity;
export type EnterpriseTeamAssignedOrganizationEdge =
  EnterpriseTeamAssignedOrganizationEdge__entity;
export type EnterpriseTeamConnection = EnterpriseTeamConnection__entity;
export type EnterpriseTeamEdge = EnterpriseTeamEdge__entity;
export type EnterpriseTeamMemberConnection =
  EnterpriseTeamMemberConnection__entity;
export type EnterpriseTeamMemberEdge = EnterpriseTeamMemberEdge__entity;
export type EnterpriseTeamMemberOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order enterprise team members by. */
  readonly field: EnterpriseTeamMemberOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseTeamMemberOrder'];
};
export type EnterpriseTeamMemberOrderField = {
  readonly kind: 'EnterpriseTeamMemberOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseTeamMemberOrderField.ID';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseTeamMemberOrderField.LOGIN';
  readonly value: null;
};
export type EnterpriseTeamOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order enterprise teams by. */
  readonly field: EnterpriseTeamOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseTeamOrder'];
};
export type EnterpriseTeamOrderField = {
  readonly kind: 'EnterpriseTeamOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseTeamOrderField.ID';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseTeamOrderField.NAME';
  readonly value: null;
};
export type EnterpriseTeamOrganizationOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order organizations by. */
  readonly field: EnterpriseTeamOrganizationOrderField;
} & {
  readonly [nominal]: readonly ['EnterpriseTeamOrganizationOrder'];
};
export type EnterpriseTeamOrganizationOrderField = {
  readonly kind: 'EnterpriseTeamOrganizationOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseTeamOrganizationOrderField.ID';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseTeamOrganizationOrderField.LOGIN';
  readonly value: null;
};
export type EnterpriseTeamOrganizationSelectionType = {
  readonly kind: 'EnterpriseTeamOrganizationSelectionType.ALL';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseTeamOrganizationSelectionType.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseTeamOrganizationSelectionType.SELECTED';
  readonly value: null;
};
export type EnterpriseUserAccount = {
  /** The Node ID of the EnterpriseUserAccount object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['EnterpriseUserAccount'];
};
export type EnterpriseUserAccountMembershipRole = {
  readonly kind: 'EnterpriseUserAccountMembershipRole.MEMBER';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseUserAccountMembershipRole.OWNER';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseUserAccountMembershipRole.UNAFFILIATED';
  readonly value: null;
};
export type EnterpriseUserDeployment = {
  readonly kind: 'EnterpriseUserDeployment.CLOUD';
  readonly value: null;
} | {
  readonly kind: 'EnterpriseUserDeployment.SERVER';
  readonly value: null;
};
export type Environment = {
  /** The Node ID of the Environment object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Environment'];
};
export type EnvironmentConnection = EnvironmentConnection__entity;
export type EnvironmentEdge = EnvironmentEdge__entity;
export type EnvironmentOrderField = {
  readonly kind: 'EnvironmentOrderField.NAME';
  readonly value: null;
};
export type EnvironmentPinnedFilterField = {
  readonly kind: 'EnvironmentPinnedFilterField.ALL';
  readonly value: null;
} | {
  readonly kind: 'EnvironmentPinnedFilterField.NONE';
  readonly value: null;
} | {
  readonly kind: 'EnvironmentPinnedFilterField.ONLY';
  readonly value: null;
};
export type Environments = {
  /** The direction in which to order environments by the specified field. */
  readonly direction: OrderDirection;
  /** The field to order environments by. */
  readonly field: EnvironmentOrderField;
} & {
  readonly [nominal]: readonly ['Environments'];
};
export type ExternalIdentity = {
  /** The Node ID of the ExternalIdentity object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ExternalIdentity'];
};
export type ExternalIdentityAttribute = ExternalIdentityAttribute__entity;
export type ExternalIdentityConnection = ExternalIdentityConnection__entity;
export type ExternalIdentityEdge = ExternalIdentityEdge__entity;
export type ExternalIdentitySamlAttributes =
  ExternalIdentitySamlAttributes__entity;
export type ExternalIdentityScimAttributes =
  ExternalIdentityScimAttributes__entity;
export type FileDeletion = {
  /** The path to delete */
  readonly path: string;
} & {
  readonly [nominal]: readonly ['FileDeletion'];
};
export type FileExtensionRestrictionParameters =
  FileExtensionRestrictionParameters__entity;
export type FileExtensionRestrictionParametersInput = {
  /** The file extensions that are restricted from being pushed to the commit graph. */
  readonly restrictedFileExtensions: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['FileExtensionRestrictionParametersInput'];
};
export type FilePathRestrictionParameters =
  FilePathRestrictionParameters__entity;
export type FilePathRestrictionParametersInput = {
  /** Files matching these patterns are allowed even when they also match a restricted path. */
  readonly ignoredFilePaths: Type1__Option;
  /** The file paths that are restricted from being pushed to the commit graph. */
  readonly restrictedFilePaths: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['FilePathRestrictionParametersInput'];
};
export type FileViewedState = {
  readonly kind: 'FileViewedState.DISMISSED';
  readonly value: null;
} | {
  readonly kind: 'FileViewedState.UNVIEWED';
  readonly value: null;
} | {
  readonly kind: 'FileViewedState.VIEWED';
  readonly value: null;
};
export type FollowOrganizationInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the organization to follow. */
  readonly organizationId: string;
} & {
  readonly [nominal]: readonly ['FollowOrganizationInput'];
};
export type FollowOrganizationPayload = FollowOrganizationPayload__entity;
export type FollowUserInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the user to follow. */
  readonly userId: string;
} & {
  readonly [nominal]: readonly ['FollowUserInput'];
};
export type FollowUserPayload = FollowUserPayload__entity;
export type FollowerConnection = FollowerConnection__entity;
export type FollowingConnection = FollowingConnection__entity;
export type FundingLink = FundingLink__entity;
export type FundingPlatform = {
  readonly kind: 'FundingPlatform.BUY_ME_A_COFFEE';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.COMMUNITY_BRIDGE';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.CUSTOM';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.GITHUB';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.ISSUEHUNT';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.KO_FI';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.LFX_CROWDFUNDING';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.LIBERAPAY';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.OPEN_COLLECTIVE';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.PATREON';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.POLAR';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.THANKS_DEV';
  readonly value: null;
} | {
  readonly kind: 'FundingPlatform.TIDELIFT';
  readonly value: null;
};
export type GenericHovercardContext = GenericHovercardContext__entity;
export type Gist = {
  /** The Node ID of the Gist object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Gist'];
};
export type GistComment = {
  /** The Node ID of the GistComment object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['GistComment'];
};
export type GistCommentConnection = GistCommentConnection__entity;
export type GistCommentEdge = GistCommentEdge__entity;
export type GistConnection = GistConnection__entity;
export type GistEdge = GistEdge__entity;
export type GistFile = GistFile__entity;
export type GistOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order repositories by. */
  readonly field: GistOrderField;
} & {
  readonly [nominal]: readonly ['GistOrder'];
};
export type GistOrderField = {
  readonly kind: 'GistOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'GistOrderField.PUSHED_AT';
  readonly value: null;
} | {
  readonly kind: 'GistOrderField.UPDATED_AT';
  readonly value: null;
};
export type GistPrivacy = {
  readonly kind: 'GistPrivacy.ALL';
  readonly value: null;
} | {
  readonly kind: 'GistPrivacy.PUBLIC';
  readonly value: null;
} | {
  readonly kind: 'GistPrivacy.SECRET';
  readonly value: null;
};
export type GitActor = GitActor__entity;
export type GitActorConnection = GitActorConnection__entity;
export type GitActorEdge = GitActorEdge__entity;
export type GitHubMetadata = GitHubMetadata__entity;
export type GitSignatureState = {
  readonly kind: 'GitSignatureState.BAD_CERT';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.BAD_EMAIL';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.EXPIRED_KEY';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.GPGVERIFY_ERROR';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.GPGVERIFY_UNAVAILABLE';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.INVALID';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.MALFORMED_SIG';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.NOT_SIGNING_KEY';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.NO_USER';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.OCSP_ERROR';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.OCSP_PENDING';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.OCSP_REVOKED';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.UNKNOWN_KEY';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.UNKNOWN_SIG_TYPE';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.UNSIGNED';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.UNVERIFIED_EMAIL';
  readonly value: null;
} | {
  readonly kind: 'GitSignatureState.VALID';
  readonly value: null;
};
export type GpgSignature = GpgSignature__entity;
export type GrantEnterpriseOrganizationsMigratorRoleInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise to which all organizations managed by it will be granted the migrator role. */
  readonly enterpriseId: string;
  /** The login of the user to grant the migrator role */
  readonly login: string;
} & {
  readonly [nominal]: readonly [
    'GrantEnterpriseOrganizationsMigratorRoleInput',
  ];
};
export type GrantEnterpriseOrganizationsMigratorRolePayload =
  GrantEnterpriseOrganizationsMigratorRolePayload__entity;
export type GrantMigratorRoleInput = {
  /** The user login or Team slug to grant the migrator role. */
  readonly actor: string;
  /** Specifies the type of the actor, can be either USER or TEAM. */
  readonly actorType: ActorType;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the organization that the user/team belongs to. */
  readonly organizationId: string;
} & {
  readonly [nominal]: readonly ['GrantMigratorRoleInput'];
};
export type GrantMigratorRolePayload = GrantMigratorRolePayload__entity;
export type GraphQLFetch = GraphQLFetch__entity;
export type GraphQLStore = GraphQLStore__entity;
export type HeadRefDeletedEvent = {
  /** The Node ID of the HeadRefDeletedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['HeadRefDeletedEvent'];
};
export type HeadRefForcePushedEvent = {
  /** The Node ID of the HeadRefForcePushedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['HeadRefForcePushedEvent'];
};
export type HeadRefRestoredEvent = {
  /** The Node ID of the HeadRefRestoredEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['HeadRefRestoredEvent'];
};
export type Hovercard = Hovercard__entity;
export type IdentityProviderConfigurationState = {
  readonly kind: 'IdentityProviderConfigurationState.CONFIGURED';
  readonly value: null;
} | {
  readonly kind: 'IdentityProviderConfigurationState.ENFORCED';
  readonly value: null;
} | {
  readonly kind: 'IdentityProviderConfigurationState.UNCONFIGURED';
  readonly value: null;
};
export type ImportProjectInput = {
  /** The description of Project. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** A list of columns containing issues and pull requests. */
  readonly columnImports: ReadonlyArray<ProjectColumnImport>;
  /** The name of Project. */
  readonly name: string;
  /** The name of the Organization or User to create the Project under. */
  readonly ownerName: string;
  /** Whether the Project is public or not. */
  readonly public: Option<boolean>;
} & {
  readonly [nominal]: readonly ['ImportProjectInput'];
};
export type ImportProjectPayload = ImportProjectPayload__entity;
export type InviteEnterpriseAdminInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The email of the person to invite as an administrator. */
  readonly email: Option<string>;
  /** The ID of the enterprise to which you want to invite an administrator. */
  readonly enterpriseId: string;
  /** The login of a user to invite as an administrator. */
  readonly invitee: Option<string>;
  /** The role of the administrator. */
  readonly role: Option<EnterpriseAdministratorRole>;
} & {
  readonly [nominal]: readonly ['InviteEnterpriseAdminInput'];
};
export type InviteEnterpriseAdminPayload = InviteEnterpriseAdminPayload__entity;
export type InviteEnterpriseMemberInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The email of the person to invite as an unaffiliated member. */
  readonly email: Option<string>;
  /** The ID of the enterprise to which you want to invite an unaffiliated member. */
  readonly enterpriseId: string;
  /** The login of a user to invite as an unaffiliated member. */
  readonly invitee: Option<string>;
} & {
  readonly [nominal]: readonly ['InviteEnterpriseMemberInput'];
};
export type InviteEnterpriseMemberPayload =
  InviteEnterpriseMemberPayload__entity;
export type IpAllowListEnabledSettingValue = {
  readonly kind: 'IpAllowListEnabledSettingValue.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'IpAllowListEnabledSettingValue.ENABLED';
  readonly value: null;
};
export type IpAllowListEntry = {
  /** The Node ID of the IpAllowListEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IpAllowListEntry'];
};
export type IpAllowListEntryConnection = IpAllowListEntryConnection__entity;
export type IpAllowListEntryEdge = IpAllowListEntryEdge__entity;
export type IpAllowListEntryOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order IP allow list entries by. */
  readonly field: IpAllowListEntryOrderField;
} & {
  readonly [nominal]: readonly ['IpAllowListEntryOrder'];
};
export type IpAllowListEntryOrderField = {
  readonly kind: 'IpAllowListEntryOrderField.ALLOW_LIST_VALUE';
  readonly value: null;
} | {
  readonly kind: 'IpAllowListEntryOrderField.CREATED_AT';
  readonly value: null;
};
export type IpAllowListForInstalledAppsEnabledSettingValue = {
  readonly kind: 'IpAllowListForInstalledAppsEnabledSettingValue.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'IpAllowListForInstalledAppsEnabledSettingValue.ENABLED';
  readonly value: null;
};
export type IpAllowListUserLevelEnforcementEnabledSettingValue = {
  readonly kind: 'IpAllowListUserLevelEnforcementEnabledSettingValue.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'IpAllowListUserLevelEnforcementEnabledSettingValue.ENABLED';
  readonly value: null;
};
export type Issue = {
  /** The Node ID of the Issue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Issue'];
};
export type IssueClosedStateReason = {
  readonly kind: 'IssueClosedStateReason.COMPLETED';
  readonly value: null;
} | {
  readonly kind: 'IssueClosedStateReason.DUPLICATE';
  readonly value: null;
} | {
  readonly kind: 'IssueClosedStateReason.NOT_PLANNED';
  readonly value: null;
};
export type IssueComment = {
  /** The Node ID of the IssueComment object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueComment'];
};
export type IssueCommentConnection = IssueCommentConnection__entity;
export type IssueCommentEdge = IssueCommentEdge__entity;
export type IssueCommentOrder = {
  /** The direction in which to order issue comments by the specified field. */
  readonly direction: OrderDirection;
  /** The field in which to order issue comments by. */
  readonly field: IssueCommentOrderField;
} & {
  readonly [nominal]: readonly ['IssueCommentOrder'];
};
export type IssueCommentOrderField = {
  readonly kind: 'IssueCommentOrderField.UPDATED_AT';
  readonly value: null;
};
export type IssueCommentPinnedEvent = {
  /** The Node ID of the IssueCommentPinnedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueCommentPinnedEvent'];
};
export type IssueCommentUnpinnedEvent = {
  /** The Node ID of the IssueCommentUnpinnedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueCommentUnpinnedEvent'];
};
export type IssueConnection = IssueConnection__entity;
export type IssueContributionsByRepository =
  IssueContributionsByRepository__entity;
export type IssueCreationPolicy = {
  readonly kind: 'IssueCreationPolicy.ALL';
  readonly value: null;
} | {
  readonly kind: 'IssueCreationPolicy.COLLABORATORS_ONLY';
  readonly value: null;
};
export type IssueDependenciesSummary = IssueDependenciesSummary__entity;
export type IssueDependencyOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order issue dependencies by. */
  readonly field: IssueDependencyOrderField;
} & {
  readonly [nominal]: readonly ['IssueDependencyOrder'];
};
export type IssueDependencyOrderField = {
  readonly kind: 'IssueDependencyOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'IssueDependencyOrderField.DEPENDENCY_ADDED_AT';
  readonly value: null;
};
export type IssueEdge = IssueEdge__entity;
export type IssueEventConfidenceLevel = {
  readonly kind: 'IssueEventConfidenceLevel.HIGH';
  readonly value: null;
} | {
  readonly kind: 'IssueEventConfidenceLevel.LOW';
  readonly value: null;
} | {
  readonly kind: 'IssueEventConfidenceLevel.MEDIUM';
  readonly value: null;
};
export type IssueFieldAddedEvent = {
  /** The Node ID of the IssueFieldAddedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldAddedEvent'];
};
export type IssueFieldChangedEvent = {
  /** The Node ID of the IssueFieldChangedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldChangedEvent'];
};
export type IssueFieldCreateOrUpdateInput = {
  /** The confidence level the agent had when selecting this value. */
  readonly confidence: Option<IssueEventConfidenceLevel>;
  /** The date value, for a date field */
  readonly dateValue: Option<string>;
  /** Set to true to delete the field value */
  readonly delete: Option<boolean>;
  /** The ID of the issue field */
  readonly fieldId: string;
  /** The IDs of the selected options, for a multi select field */
  readonly multiSelectOptionIds: Type1__Option;
  /** The numeric value, for a number field */
  readonly numberValue: Option<number>;
  /** Optional rationale describing why this value was selected. Max 280 characters. */
  readonly rationale: Option<string>;
  /** The ID of the selected option, for a single select field */
  readonly singleSelectOptionId: Option<string>;
  /** If true, the value is stored as a pending suggestion for human review rather than being applied directly. */
  readonly suggest: Option<boolean>;
  /** The text value, for a text field */
  readonly textValue: Option<string>;
} & {
  readonly [nominal]: readonly ['IssueFieldCreateOrUpdateInput'];
};
export type IssueFieldDataType = {
  readonly kind: 'IssueFieldDataType.DATE';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldDataType.MULTI_SELECT';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldDataType.NUMBER';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldDataType.SINGLE_SELECT';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldDataType.TEXT';
  readonly value: null;
};
export type IssueFieldDate = {
  /** The Node ID of the IssueFieldDate object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldDate'];
};
export type IssueFieldDateValue = {
  /** The Node ID of the IssueFieldDateValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldDateValue'];
};
export type IssueFieldMultiSelect = {
  /** The Node ID of the IssueFieldMultiSelect object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldMultiSelect'];
};
export type IssueFieldMultiSelectValue = {
  /** The Node ID of the IssueFieldMultiSelectValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldMultiSelectValue'];
};
export type IssueFieldNumber = {
  /** The Node ID of the IssueFieldNumber object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldNumber'];
};
export type IssueFieldNumberValue = {
  /** The Node ID of the IssueFieldNumberValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldNumberValue'];
};
export type IssueFieldOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order issue fields by. */
  readonly field: IssueFieldOrderField;
} & {
  readonly [nominal]: readonly ['IssueFieldOrder'];
};
export type IssueFieldOrderField = {
  readonly kind: 'IssueFieldOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldOrderField.NAME';
  readonly value: null;
};
export type IssueFieldRemovedEvent = {
  /** The Node ID of the IssueFieldRemovedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldRemovedEvent'];
};
export type IssueFieldSingleSelect = {
  /** The Node ID of the IssueFieldSingleSelect object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldSingleSelect'];
};
export type IssueFieldSingleSelectOption = {
  /** The Node ID of the IssueFieldSingleSelectOption object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldSingleSelectOption'];
};
export type IssueFieldSingleSelectOptionColor = {
  readonly kind: 'IssueFieldSingleSelectOptionColor.BLUE';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldSingleSelectOptionColor.GRAY';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldSingleSelectOptionColor.GREEN';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldSingleSelectOptionColor.ORANGE';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldSingleSelectOptionColor.PINK';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldSingleSelectOptionColor.PURPLE';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldSingleSelectOptionColor.RED';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldSingleSelectOptionColor.YELLOW';
  readonly value: null;
};
export type IssueFieldSingleSelectOptionInput = {
  /** The color associated with the option. */
  readonly color: IssueFieldSingleSelectOptionColor;
  /** A description of the option. */
  readonly description: Option<string>;
  /** The name of the option. */
  readonly name: string;
  /** The priority of the option in the list. */
  readonly priority: number;
} & {
  readonly [nominal]: readonly ['IssueFieldSingleSelectOptionInput'];
};
export type IssueFieldSingleSelectValue = {
  /** The Node ID of the IssueFieldSingleSelectValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldSingleSelectValue'];
};
export type IssueFieldText = {
  /** The Node ID of the IssueFieldText object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldText'];
};
export type IssueFieldTextValue = {
  /** The Node ID of the IssueFieldTextValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueFieldTextValue'];
};
export type IssueFieldTimelineOption = IssueFieldTimelineOption__entity;
export type IssueFieldUpdateInput = {
  /** The name of the issue field. */
  readonly fieldName: string;
  /** The operation to perform. */
  readonly operation: IssueFieldUpdateOperation;
  /** The value or comma-separated option names for the operation. */
  readonly value: Option<string>;
} & {
  readonly [nominal]: readonly ['IssueFieldUpdateInput'];
};
export type IssueFieldUpdateOperation = {
  readonly kind: 'IssueFieldUpdateOperation.ADD';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldUpdateOperation.CLEAR';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldUpdateOperation.REMOVE';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldUpdateOperation.SET';
  readonly value: null;
};
export type IssueFieldValueConnection = IssueFieldValueConnection__entity;
export type IssueFieldValueEdge = IssueFieldValueEdge__entity;
export type IssueFieldValueFilter = {
  /** Matches a date issue field value (YYYY-MM-DD). */
  readonly dateValue: Option<string>;
  /** The ID of the issue field to filter by. Exactly one of `fieldId` or `fieldName` must be provided. */
  readonly fieldId: Option<string>;
  /** The name of the issue field to filter by. Exactly one of `fieldId` or `fieldName` must be provided. */
  readonly fieldName: Option<string>;
  /** Matches issues containing all of the multi-select issue field option IDs. */
  readonly multiSelectOptionIds: Type1__Option;
  /** Matches issues containing all of the multi-select issue field option names. */
  readonly multiSelectOptionValues: Type1__Option;
  /** Matches a numeric issue field value. */
  readonly numberValue: Option<number>;
  /** Matches a single-select issue field option by ID. */
  readonly singleSelectOptionId: Option<string>;
  /** Matches a single-select issue field option by name. */
  readonly singleSelectOptionValue: Option<string>;
  /** Matches a text issue field value. */
  readonly textValue: Option<string>;
} & {
  readonly [nominal]: readonly ['IssueFieldValueFilter'];
};
export type IssueFieldVisibility = {
  readonly kind: 'IssueFieldVisibility.ALL';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldVisibility.ORG_ONLY';
  readonly value: null;
} | {
  readonly kind: 'IssueFieldVisibility.RESTRICTED';
  readonly value: null;
};
export type IssueFieldsConnection = IssueFieldsConnection__entity;
export type IssueFieldsEdge = IssueFieldsEdge__entity;
export type IssueOrder = {
  /** The direction in which to order issues by the specified field. */
  readonly direction: OrderDirection;
  /** The field in which to order issues by. */
  readonly field: IssueOrderField;
} & {
  readonly [nominal]: readonly ['IssueOrder'];
};
export type IssueOrderField = {
  readonly kind: 'IssueOrderField.COMMENTS';
  readonly value: null;
} | {
  readonly kind: 'IssueOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'IssueOrderField.UPDATED_AT';
  readonly value: null;
};
export type IssueRelatesToOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order related issues by. */
  readonly field: IssueRelatesToOrderField;
} & {
  readonly [nominal]: readonly ['IssueRelatesToOrder'];
};
export type IssueRelatesToOrderField = {
  readonly kind: 'IssueRelatesToOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'IssueRelatesToOrderField.RELATES_TO_ADDED_AT';
  readonly value: null;
};
export type IssueSearchType = {
  readonly kind: 'IssueSearchType.HYBRID';
  readonly value: null;
} | {
  readonly kind: 'IssueSearchType.LEXICAL';
  readonly value: null;
} | {
  readonly kind: 'IssueSearchType.SEMANTIC';
  readonly value: null;
};
export type IssueState = {
  readonly kind: 'IssueState.CLOSED';
  readonly value: null;
} | {
  readonly kind: 'IssueState.OPEN';
  readonly value: null;
};
export type IssueStateReason = {
  readonly kind: 'IssueStateReason.COMPLETED';
  readonly value: null;
} | {
  readonly kind: 'IssueStateReason.DUPLICATE';
  readonly value: null;
} | {
  readonly kind: 'IssueStateReason.NOT_PLANNED';
  readonly value: null;
} | {
  readonly kind: 'IssueStateReason.REOPENED';
  readonly value: null;
};
export type IssueStateUpdateInput = {
  /** The confidence level the agent had when suggesting this close. Only meaningful when `value` is `CLOSED`. */
  readonly confidence: Option<IssueEventConfidenceLevel>;
  /**
   * The ID of the issue that this is a duplicate of. Only meaningful when `value`
   * is `CLOSED` and `stateReason` is `DUPLICATE`.
   */
  readonly duplicateIssueId: Option<string>;
  /** Optional rationale describing why the issue is being closed. Only meaningful when `value` is `CLOSED`. Max 280 characters. */
  readonly rationale: Option<string>;
  /** The reason for closing the issue. Only meaningful when `value` is `CLOSED`. */
  readonly stateReason: Option<IssueClosedStateReason>;
  /**
   * If true, the close is stored as a pending suggestion for human review rather
   * than being applied directly. Only meaningful when `value` is `CLOSED`;
   * silently ignored otherwise.
   */
  readonly suggest: Option<boolean>;
  /** The target state. */
  readonly value: IssueState;
} & {
  readonly [nominal]: readonly ['IssueStateUpdateInput'];
};
export type IssueTemplate = IssueTemplate__entity;
export type IssueTimelineConnection = IssueTimelineConnection__entity;
export type IssueTimelineItemEdge = IssueTimelineItemEdge__entity;
export type IssueTimelineItemsConnection = IssueTimelineItemsConnection__entity;
export type IssueTimelineItemsEdge = IssueTimelineItemsEdge__entity;
export type IssueTimelineItemsItemType = {
  readonly kind: 'IssueTimelineItemsItemType.ADDED_TO_PROJECT_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ADDED_TO_PROJECT_V2_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ASSIGNED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.BLOCKED_BY_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.BLOCKED_BY_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.BLOCKING_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.BLOCKING_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.CLOSED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.COMMENT_DELETED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.CONNECTED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.CONVERTED_FROM_DRAFT_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.CONVERTED_NOTE_TO_ISSUE_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.CONVERTED_TO_DISCUSSION_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.CROSS_REFERENCED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.DEMILESTONED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.DISCONNECTED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ISSUE_COMMENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ISSUE_COMMENT_PINNED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ISSUE_COMMENT_UNPINNED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ISSUE_FIELD_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ISSUE_FIELD_CHANGED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ISSUE_FIELD_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ISSUE_TYPE_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ISSUE_TYPE_CHANGED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.ISSUE_TYPE_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.LABELED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.LOCKED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.MARKED_AS_DUPLICATE_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.MENTIONED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.MILESTONED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.MOVED_COLUMNS_IN_PROJECT_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.PARENT_ISSUE_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.PARENT_ISSUE_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.PINNED_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'IssueTimelineItemsItemType.PROJECT_V2_ITEM_STATUS_CHANGED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.REFERENCED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.REMOVED_FROM_PROJECT_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.REMOVED_FROM_PROJECT_V2_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.RENAMED_TITLE_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.REOPENED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.SUBSCRIBED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.SUB_ISSUE_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.SUB_ISSUE_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.TRANSFERRED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.UNASSIGNED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.UNLABELED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.UNLOCKED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.UNMARKED_AS_DUPLICATE_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.UNPINNED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.UNSUBSCRIBED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'IssueTimelineItemsItemType.USER_BLOCKED_EVENT';
  readonly value: null;
};
export type IssueType = {
  /** The Node ID of the IssueType object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueType'];
};
export type IssueTypeAddedEvent = {
  /** The Node ID of the IssueTypeAddedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueTypeAddedEvent'];
};
export type IssueTypeChangedEvent = {
  /** The Node ID of the IssueTypeChangedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueTypeChangedEvent'];
};
export type IssueTypeColor = {
  readonly kind: 'IssueTypeColor.BLUE';
  readonly value: null;
} | {
  readonly kind: 'IssueTypeColor.GRAY';
  readonly value: null;
} | {
  readonly kind: 'IssueTypeColor.GREEN';
  readonly value: null;
} | {
  readonly kind: 'IssueTypeColor.ORANGE';
  readonly value: null;
} | {
  readonly kind: 'IssueTypeColor.PINK';
  readonly value: null;
} | {
  readonly kind: 'IssueTypeColor.PURPLE';
  readonly value: null;
} | {
  readonly kind: 'IssueTypeColor.RED';
  readonly value: null;
} | {
  readonly kind: 'IssueTypeColor.YELLOW';
  readonly value: null;
};
export type IssueTypeConnection = IssueTypeConnection__entity;
export type IssueTypeEdge = IssueTypeEdge__entity;
export type IssueTypeOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order issue types by. */
  readonly field: IssueTypeOrderField;
} & {
  readonly [nominal]: readonly ['IssueTypeOrder'];
};
export type IssueTypeOrderField = {
  readonly kind: 'IssueTypeOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'IssueTypeOrderField.NAME';
  readonly value: null;
};
export type IssueTypeRemovedEvent = {
  /** The Node ID of the IssueTypeRemovedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['IssueTypeRemovedEvent'];
};
export type IssueTypeUpdateInput = {
  /** The confidence level the agent had when selecting this value. */
  readonly confidence: Option<IssueEventConfidenceLevel>;
  /** The ID of the Issue Type to set on this issue. Pass null to clear the issue type. */
  readonly issueTypeId: Option<string>;
  /** Optional rationale describing why this value was selected. Max 280 characters. */
  readonly rationale: Option<string>;
  /** If true, the value is stored as a pending suggestion for human review rather than being applied directly. */
  readonly suggest: Option<boolean>;
} & {
  readonly [nominal]: readonly ['IssueTypeUpdateInput'];
};
export type IssueUpdateIntent = IssueUpdateIntent__entity;
export type JoinedGitHubContribution = JoinedGitHubContribution__entity;
export type Label = {
  /** The Node ID of the Label object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Label'];
};
export type LabelConnection = LabelConnection__entity;
export type LabelEdge = LabelEdge__entity;
export type LabelOrder = {
  /** The direction in which to order labels by the specified field. */
  readonly direction: OrderDirection;
  /** The field in which to order labels by. */
  readonly field: LabelOrderField;
} & {
  readonly [nominal]: readonly ['LabelOrder'];
};
export type LabelOrderField = {
  readonly kind: 'LabelOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'LabelOrderField.ISSUE_COUNT';
  readonly value: null;
} | {
  readonly kind: 'LabelOrderField.NAME';
  readonly value: null;
};
export type LabelUpdateInput = {
  /** The confidence level the agent had when selecting this value. */
  readonly confidence: Option<IssueEventConfidenceLevel>;
  /** The ID of the Label. */
  readonly labelId: string;
  /** Optional rationale describing why this value was selected. Max 280 characters. */
  readonly rationale: Option<string>;
  /** If true, the value is stored as a pending suggestion for human review rather than being applied directly. */
  readonly suggest: Option<boolean>;
} & {
  readonly [nominal]: readonly ['LabelUpdateInput'];
};
export type LabeledEvent = {
  /** The Node ID of the LabeledEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['LabeledEvent'];
};
export type Language = {
  /** The Node ID of the Language object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Language'];
};
export type LanguageConnection = LanguageConnection__entity;
export type LanguageEdge = LanguageEdge__entity;
export type LanguageOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order languages by. */
  readonly field: LanguageOrderField;
} & {
  readonly [nominal]: readonly ['LanguageOrder'];
};
export type LanguageOrderField = {
  readonly kind: 'LanguageOrderField.SIZE';
  readonly value: null;
};
export type LexicalFallbackReason = {
  readonly kind: 'LexicalFallbackReason.NON_ISSUE_TARGET';
  readonly value: null;
} | {
  readonly kind: 'LexicalFallbackReason.NO_ACCESSIBLE_REPOS';
  readonly value: null;
} | {
  readonly kind: 'LexicalFallbackReason.NO_TEXT_TERMS';
  readonly value: null;
} | {
  readonly kind: 'LexicalFallbackReason.ONLY_NON_SEMANTIC_FIELDS_REQUESTED';
  readonly value: null;
} | {
  readonly kind: 'LexicalFallbackReason.OR_BOOLEAN_NOT_SUPPORTED';
  readonly value: null;
} | {
  readonly kind: 'LexicalFallbackReason.QUOTED_TEXT';
  readonly value: null;
} | {
  readonly kind: 'LexicalFallbackReason.SERVER_ERROR';
  readonly value: null;
};
export type License = {
  /** The Node ID of the License object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['License'];
};
export type LicenseRule = LicenseRule__entity;
export type LinkProjectV2ToRepositoryInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the project to link to the repository. */
  readonly projectId: string;
  /** The ID of the repository to link to the project. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['LinkProjectV2ToRepositoryInput'];
};
export type LinkProjectV2ToRepositoryPayload =
  LinkProjectV2ToRepositoryPayload__entity;
export type LinkProjectV2ToTeamInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the project to link to the team. */
  readonly projectId: string;
  /** The ID of the team to link to the project. */
  readonly teamId: string;
} & {
  readonly [nominal]: readonly ['LinkProjectV2ToTeamInput'];
};
export type LinkProjectV2ToTeamPayload = LinkProjectV2ToTeamPayload__entity;
export type LinkRepositoryToProjectInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Project to link to a Repository */
  readonly projectId: string;
  /** The ID of the Repository to link to a Project. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['LinkRepositoryToProjectInput'];
};
export type LinkRepositoryToProjectPayload =
  LinkRepositoryToProjectPayload__entity;
export type LinkedBranch = {
  /** The Node ID of the LinkedBranch object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['LinkedBranch'];
};
export type LinkedBranchConnection = LinkedBranchConnection__entity;
export type LinkedBranchEdge = LinkedBranchEdge__entity;
export type LockLockableInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** A reason for why the item will be locked. */
  readonly lockReason: Option<LockReason>;
  /** ID of the item to be locked. */
  readonly lockableId: string;
} & {
  readonly [nominal]: readonly ['LockLockableInput'];
};
export type LockLockablePayload = LockLockablePayload__entity;
export type LockReason = {
  readonly kind: 'LockReason.OFF_TOPIC';
  readonly value: null;
} | {
  readonly kind: 'LockReason.RESOLVED';
  readonly value: null;
} | {
  readonly kind: 'LockReason.SPAM';
  readonly value: null;
} | {
  readonly kind: 'LockReason.TOO_HEATED';
  readonly value: null;
};
export type LockedEvent = {
  /** The Node ID of the LockedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['LockedEvent'];
};
export type Mannequin = {
  /** The Node ID of the Mannequin object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Mannequin'];
};
export type MannequinConnection = MannequinConnection__entity;
export type MannequinEdge = MannequinEdge__entity;
export type MannequinOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order mannequins by. */
  readonly field: MannequinOrderField;
} & {
  readonly [nominal]: readonly ['MannequinOrder'];
};
export type MannequinOrderField = {
  readonly kind: 'MannequinOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'MannequinOrderField.LOGIN';
  readonly value: null;
};
export type MarkDiscussionCommentAsAnswerInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the discussion comment to mark as an answer. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MarkDiscussionCommentAsAnswerInput'];
};
export type MarkDiscussionCommentAsAnswerPayload =
  MarkDiscussionCommentAsAnswerPayload__entity;
export type MarkFileAsViewedInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The path of the file to mark as viewed */
  readonly path: string;
  /** The Node ID of the pull request. */
  readonly pullRequestId: string;
} & {
  readonly [nominal]: readonly ['MarkFileAsViewedInput'];
};
export type MarkFileAsViewedPayload = MarkFileAsViewedPayload__entity;
export type MarkProjectV2AsTemplateInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Project to mark as a template. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['MarkProjectV2AsTemplateInput'];
};
export type MarkProjectV2AsTemplatePayload =
  MarkProjectV2AsTemplatePayload__entity;
export type MarkPullRequestReadyForReviewInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the pull request to be marked as ready for review. */
  readonly pullRequestId: string;
} & {
  readonly [nominal]: readonly ['MarkPullRequestReadyForReviewInput'];
};
export type MarkPullRequestReadyForReviewPayload =
  MarkPullRequestReadyForReviewPayload__entity;
export type MarkedAsDuplicateEvent = {
  /** The Node ID of the MarkedAsDuplicateEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MarkedAsDuplicateEvent'];
};
export type MarketplaceCategory = {
  /** The Node ID of the MarketplaceCategory object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MarketplaceCategory'];
};
export type MarketplaceListing = {
  /** The Node ID of the MarketplaceListing object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MarketplaceListing'];
};
export type MarketplaceListingConnection = MarketplaceListingConnection__entity;
export type MarketplaceListingEdge = MarketplaceListingEdge__entity;
export type MaxFilePathLengthParameters = MaxFilePathLengthParameters__entity;
export type MaxFilePathLengthParametersInput = {
  /** The maximum amount of characters allowed in file paths. */
  readonly maxFilePathLength: number;
} & {
  readonly [nominal]: readonly ['MaxFilePathLengthParametersInput'];
};
export type MaxFileSizeParameters = MaxFileSizeParameters__entity;
export type MaxFileSizeParametersInput = {
  /** Files matching these patterns may exceed the maximum size. */
  readonly ignoredFilePaths: Type1__Option;
  /** The maximum file size allowed in megabytes. This limit does not apply to Git Large File Storage (Git LFS). */
  readonly maxFileSize: number;
} & {
  readonly [nominal]: readonly ['MaxFileSizeParametersInput'];
};
export type MemberFeatureRequestNotification = {
  /** The Node ID of the MemberFeatureRequestNotification object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MemberFeatureRequestNotification'];
};
export type MembersCanDeleteReposClearAuditEntry = {
  /** The Node ID of the MembersCanDeleteReposClearAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MembersCanDeleteReposClearAuditEntry'];
};
export type MembersCanDeleteReposDisableAuditEntry = {
  /** The Node ID of the MembersCanDeleteReposDisableAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MembersCanDeleteReposDisableAuditEntry'];
};
export type MembersCanDeleteReposEnableAuditEntry = {
  /** The Node ID of the MembersCanDeleteReposEnableAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MembersCanDeleteReposEnableAuditEntry'];
};
export type MentionedEvent = {
  /** The Node ID of the MentionedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MentionedEvent'];
};
export type MergeBranchInput = {
  /** The email address to associate with this commit. */
  readonly authorEmail: Option<string>;
  /** The name of the base branch that the provided head will be merged into. */
  readonly base: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Message to use for the merge commit. If omitted, a default will be used. */
  readonly commitMessage: Option<string>;
  /** The head to merge into the base branch. This can be a branch name or a commit GitObjectID. */
  readonly head: string;
  /** The Node ID of the Repository containing the base branch that will be modified. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['MergeBranchInput'];
};
export type MergeBranchPayload = MergeBranchPayload__entity;
export type MergeCommitMessage = {
  readonly kind: 'MergeCommitMessage.BLANK';
  readonly value: null;
} | {
  readonly kind: 'MergeCommitMessage.PR_BODY';
  readonly value: null;
} | {
  readonly kind: 'MergeCommitMessage.PR_TITLE';
  readonly value: null;
};
export type MergeCommitTitle = {
  readonly kind: 'MergeCommitTitle.MERGE_MESSAGE';
  readonly value: null;
} | {
  readonly kind: 'MergeCommitTitle.PR_TITLE';
  readonly value: null;
};
export type MergePullRequestPayload = MergePullRequestPayload__entity;
export type MergeQueue = {
  /** The Node ID of the MergeQueue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MergeQueue'];
};
export type MergeQueueConfiguration = MergeQueueConfiguration__entity;
export type MergeQueueEntry = {
  /** The Node ID of the MergeQueueEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MergeQueueEntry'];
};
export type MergeQueueEntryConnection = MergeQueueEntryConnection__entity;
export type MergeQueueEntryEdge = MergeQueueEntryEdge__entity;
export type MergeQueueEntryState = {
  readonly kind: 'MergeQueueEntryState.AWAITING_CHECKS';
  readonly value: null;
} | {
  readonly kind: 'MergeQueueEntryState.LOCKED';
  readonly value: null;
} | {
  readonly kind: 'MergeQueueEntryState.MERGEABLE';
  readonly value: null;
} | {
  readonly kind: 'MergeQueueEntryState.QUEUED';
  readonly value: null;
} | {
  readonly kind: 'MergeQueueEntryState.UNMERGEABLE';
  readonly value: null;
};
export type MergeQueueGroupingStrategy = {
  readonly kind: 'MergeQueueGroupingStrategy.ALLGREEN';
  readonly value: null;
} | {
  readonly kind: 'MergeQueueGroupingStrategy.HEADGREEN';
  readonly value: null;
};
export type MergeQueueMergeMethod = {
  readonly kind: 'MergeQueueMergeMethod.MERGE';
  readonly value: null;
} | {
  readonly kind: 'MergeQueueMergeMethod.REBASE';
  readonly value: null;
} | {
  readonly kind: 'MergeQueueMergeMethod.SQUASH';
  readonly value: null;
};
export type MergeQueueMergingStrategy = {
  readonly kind: 'MergeQueueMergingStrategy.ALLGREEN';
  readonly value: null;
} | {
  readonly kind: 'MergeQueueMergingStrategy.HEADGREEN';
  readonly value: null;
};
export type MergeQueueParameters = MergeQueueParameters__entity;
export type MergeQueueParametersInput = {
  /**
   * Maximum time for a required status check to report a conclusion. After this
   * much time has elapsed, checks that have not reported a conclusion will be
   * assumed to have failed
   */
  readonly checkResponseTimeoutMinutes: number;
  /**
   * When set to ALLGREEN, the merge commit created by merge queue for each PR in
   * the group must pass all required checks to merge. When set to HEADGREEN, only
   * the commit at the head of the merge group, i.e. the commit containing changes
   * from all of the PRs in the group, must pass its required checks to merge.
   */
  readonly groupingStrategy: MergeQueueGroupingStrategy;
  /** Limit the number of queued pull requests requesting checks and workflow runs at the same time. */
  readonly maxEntriesToBuild: number;
  /** The maximum number of PRs that will be merged together in a group. */
  readonly maxEntriesToMerge: number;
  /** Method to use when merging changes from queued pull requests. */
  readonly mergeMethod: MergeQueueMergeMethod;
  /** The minimum number of PRs that will be merged together in a group. */
  readonly minEntriesToMerge: number;
  /**
   * The time merge queue should wait after the first PR is added to the queue for
   * the minimum group size to be met. After this time has elapsed, the minimum
   * group size will be ignored and a smaller group will be merged.
   */
  readonly minEntriesToMergeWaitMinutes: number;
} & {
  readonly [nominal]: readonly ['MergeQueueParametersInput'];
};
export type MergeStateStatus = {
  readonly kind: 'MergeStateStatus.BEHIND';
  readonly value: null;
} | {
  readonly kind: 'MergeStateStatus.BLOCKED';
  readonly value: null;
} | {
  readonly kind: 'MergeStateStatus.CLEAN';
  readonly value: null;
} | {
  readonly kind: 'MergeStateStatus.DIRTY';
  readonly value: null;
} | {
  readonly kind: 'MergeStateStatus.DRAFT';
  readonly value: null;
} | {
  readonly kind: 'MergeStateStatus.HAS_HOOKS';
  readonly value: null;
} | {
  readonly kind: 'MergeStateStatus.UNKNOWN';
  readonly value: null;
} | {
  readonly kind: 'MergeStateStatus.UNSTABLE';
  readonly value: null;
};
export type MergeableState = {
  readonly kind: 'MergeableState.CONFLICTING';
  readonly value: null;
} | {
  readonly kind: 'MergeableState.MERGEABLE';
  readonly value: null;
} | {
  readonly kind: 'MergeableState.UNKNOWN';
  readonly value: null;
};
export type MergedEvent = {
  /** The Node ID of the MergedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MergedEvent'];
};
export type MigrationSource = {
  /** The Node ID of the MigrationSource object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MigrationSource'];
};
export type MigrationSourceType = {
  readonly kind: 'MigrationSourceType.AZURE_DEVOPS';
  readonly value: null;
} | {
  readonly kind: 'MigrationSourceType.BITBUCKET_SERVER';
  readonly value: null;
} | {
  readonly kind: 'MigrationSourceType.GITHUB_ARCHIVE';
  readonly value: null;
} | {
  readonly kind: 'MigrationSourceType.GITLAB';
  readonly value: null;
};
export type MigrationState = {
  readonly kind: 'MigrationState.FAILED';
  readonly value: null;
} | {
  readonly kind: 'MigrationState.FAILED_VALIDATION';
  readonly value: null;
} | {
  readonly kind: 'MigrationState.IN_PROGRESS';
  readonly value: null;
} | {
  readonly kind: 'MigrationState.NOT_STARTED';
  readonly value: null;
} | {
  readonly kind: 'MigrationState.PENDING_VALIDATION';
  readonly value: null;
} | {
  readonly kind: 'MigrationState.QUEUED';
  readonly value: null;
} | {
  readonly kind: 'MigrationState.SUCCEEDED';
  readonly value: null;
};
export type Milestone = {
  /** The Node ID of the Milestone object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Milestone'];
};
export type MilestoneConnection = MilestoneConnection__entity;
export type MilestoneEdge = MilestoneEdge__entity;
export type MilestoneOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order milestones by. */
  readonly field: MilestoneOrderField;
} & {
  readonly [nominal]: readonly ['MilestoneOrder'];
};
export type MilestoneOrderField = {
  readonly kind: 'MilestoneOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'MilestoneOrderField.DUE_DATE';
  readonly value: null;
} | {
  readonly kind: 'MilestoneOrderField.NUMBER';
  readonly value: null;
} | {
  readonly kind: 'MilestoneOrderField.UPDATED_AT';
  readonly value: null;
};
export type MilestoneState = {
  readonly kind: 'MilestoneState.CLOSED';
  readonly value: null;
} | {
  readonly kind: 'MilestoneState.OPEN';
  readonly value: null;
};
export type MilestonedEvent = {
  /** The Node ID of the MilestonedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MilestonedEvent'];
};
export type MinimizeCommentInput = {
  /** The classification of comment */
  readonly classifier: ReportedContentClassifiers;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the subject to modify. */
  readonly subjectId: string;
} & {
  readonly [nominal]: readonly ['MinimizeCommentInput'];
};
export type MinimizeCommentPayload = MinimizeCommentPayload__entity;
export type MoveProjectCardInput = {
  /** Place the new card after the card with this id. Pass null to place it at the top. */
  readonly afterCardId: Option<string>;
  /** The id of the card to move. */
  readonly cardId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the column to move it into. */
  readonly columnId: string;
} & {
  readonly [nominal]: readonly ['MoveProjectCardInput'];
};
export type MoveProjectCardPayload = MoveProjectCardPayload__entity;
export type MoveProjectColumnInput = {
  /** Place the new column after the column with this id. Pass null to place it at the front. */
  readonly afterColumnId: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the column to move. */
  readonly columnId: string;
} & {
  readonly [nominal]: readonly ['MoveProjectColumnInput'];
};
export type MoveProjectColumnPayload = MoveProjectColumnPayload__entity;
export type MovedColumnsInProjectEvent = {
  /** The Node ID of the MovedColumnsInProjectEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['MovedColumnsInProjectEvent'];
};
export type Mutation = Mutation__entity;
export type Never = {
  readonly kind: 'Never';
  readonly value: never;
};
export type NotificationRestrictionSettingValue = {
  readonly kind: 'NotificationRestrictionSettingValue.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'NotificationRestrictionSettingValue.ENABLED';
  readonly value: null;
};
export type OIDCProvider = {
  /** The Node ID of the OIDCProvider object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OIDCProvider'];
};
export type OIDCProviderType = {
  readonly kind: 'OIDCProviderType.AAD';
  readonly value: null;
};
export type OauthApplicationCreateAuditEntry = {
  /** The Node ID of the OauthApplicationCreateAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OauthApplicationCreateAuditEntry'];
};
export type OauthApplicationCreateAuditEntryState = {
  readonly kind: 'OauthApplicationCreateAuditEntryState.ACTIVE';
  readonly value: null;
} | {
  readonly kind: 'OauthApplicationCreateAuditEntryState.PENDING_DELETION';
  readonly value: null;
} | {
  readonly kind: 'OauthApplicationCreateAuditEntryState.SUSPENDED';
  readonly value: null;
};
export type OperationType = {
  readonly kind: 'OperationType.ACCESS';
  readonly value: null;
} | {
  readonly kind: 'OperationType.AUTHENTICATION';
  readonly value: null;
} | {
  readonly kind: 'OperationType.CREATE';
  readonly value: null;
} | {
  readonly kind: 'OperationType.MODIFY';
  readonly value: null;
} | {
  readonly kind: 'OperationType.REMOVE';
  readonly value: null;
} | {
  readonly kind: 'OperationType.RESTORE';
  readonly value: null;
} | {
  readonly kind: 'OperationType.TRANSFER';
  readonly value: null;
};
export type Option<$T> =
  & ({
    readonly kind: 'Option.None';
    readonly value: null;
  } | {
    readonly kind: 'Option.Some';
    readonly value: $T;
  })
  & {
    readonly [nominal]: readonly ['Option', (value: $T) => $T];
  };
export type OrderDirection = {
  readonly kind: 'OrderDirection.ASC';
  readonly value: null;
} | {
  readonly kind: 'OrderDirection.DESC';
  readonly value: null;
};
export type OrgAddBillingManagerAuditEntry = {
  /** The Node ID of the OrgAddBillingManagerAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgAddBillingManagerAuditEntry'];
};
export type OrgAddMemberAuditEntry = {
  /** The Node ID of the OrgAddMemberAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgAddMemberAuditEntry'];
};
export type OrgAddMemberAuditEntryPermission = {
  readonly kind: 'OrgAddMemberAuditEntryPermission.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'OrgAddMemberAuditEntryPermission.READ';
  readonly value: null;
};
export type OrgBlockUserAuditEntry = {
  /** The Node ID of the OrgBlockUserAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgBlockUserAuditEntry'];
};
export type OrgConfigDisableCollaboratorsOnlyAuditEntry = {
  /** The Node ID of the OrgConfigDisableCollaboratorsOnlyAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgConfigDisableCollaboratorsOnlyAuditEntry'];
};
export type OrgConfigEnableCollaboratorsOnlyAuditEntry = {
  /** The Node ID of the OrgConfigEnableCollaboratorsOnlyAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgConfigEnableCollaboratorsOnlyAuditEntry'];
};
export type OrgCreateAuditEntry = {
  /** The Node ID of the OrgCreateAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgCreateAuditEntry'];
};
export type OrgCreateAuditEntryBillingPlan = {
  readonly kind: 'OrgCreateAuditEntryBillingPlan.BUSINESS';
  readonly value: null;
} | {
  readonly kind: 'OrgCreateAuditEntryBillingPlan.BUSINESS_PLUS';
  readonly value: null;
} | {
  readonly kind: 'OrgCreateAuditEntryBillingPlan.FREE';
  readonly value: null;
} | {
  readonly kind: 'OrgCreateAuditEntryBillingPlan.TIERED_PER_SEAT';
  readonly value: null;
} | {
  readonly kind: 'OrgCreateAuditEntryBillingPlan.UNLIMITED';
  readonly value: null;
};
export type OrgDisableOauthAppRestrictionsAuditEntry = {
  /** The Node ID of the OrgDisableOauthAppRestrictionsAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgDisableOauthAppRestrictionsAuditEntry'];
};
export type OrgDisableSamlAuditEntry = {
  /** The Node ID of the OrgDisableSamlAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgDisableSamlAuditEntry'];
};
export type OrgDisableTwoFactorRequirementAuditEntry = {
  /** The Node ID of the OrgDisableTwoFactorRequirementAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgDisableTwoFactorRequirementAuditEntry'];
};
export type OrgEnableOauthAppRestrictionsAuditEntry = {
  /** The Node ID of the OrgEnableOauthAppRestrictionsAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgEnableOauthAppRestrictionsAuditEntry'];
};
export type OrgEnableSamlAuditEntry = {
  /** The Node ID of the OrgEnableSamlAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgEnableSamlAuditEntry'];
};
export type OrgEnableTwoFactorRequirementAuditEntry = {
  /** The Node ID of the OrgEnableTwoFactorRequirementAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgEnableTwoFactorRequirementAuditEntry'];
};
export type OrgEnterpriseOwnerOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order enterprise owners by. */
  readonly field: OrgEnterpriseOwnerOrderField;
} & {
  readonly [nominal]: readonly ['OrgEnterpriseOwnerOrder'];
};
export type OrgEnterpriseOwnerOrderField = {
  readonly kind: 'OrgEnterpriseOwnerOrderField.LOGIN';
  readonly value: null;
};
export type OrgInviteMemberAuditEntry = {
  /** The Node ID of the OrgInviteMemberAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgInviteMemberAuditEntry'];
};
export type OrgInviteToBusinessAuditEntry = {
  /** The Node ID of the OrgInviteToBusinessAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgInviteToBusinessAuditEntry'];
};
export type OrgOauthAppAccessApprovedAuditEntry = {
  /** The Node ID of the OrgOauthAppAccessApprovedAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgOauthAppAccessApprovedAuditEntry'];
};
export type OrgOauthAppAccessBlockedAuditEntry = {
  /** The Node ID of the OrgOauthAppAccessBlockedAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgOauthAppAccessBlockedAuditEntry'];
};
export type OrgOauthAppAccessDeniedAuditEntry = {
  /** The Node ID of the OrgOauthAppAccessDeniedAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgOauthAppAccessDeniedAuditEntry'];
};
export type OrgOauthAppAccessRequestedAuditEntry = {
  /** The Node ID of the OrgOauthAppAccessRequestedAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgOauthAppAccessRequestedAuditEntry'];
};
export type OrgOauthAppAccessUnblockedAuditEntry = {
  /** The Node ID of the OrgOauthAppAccessUnblockedAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgOauthAppAccessUnblockedAuditEntry'];
};
export type OrgRemoveBillingManagerAuditEntry = {
  /** The Node ID of the OrgRemoveBillingManagerAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgRemoveBillingManagerAuditEntry'];
};
export type OrgRemoveBillingManagerAuditEntryReason = {
  readonly kind:
    'OrgRemoveBillingManagerAuditEntryReason.SAML_EXTERNAL_IDENTITY_MISSING';
  readonly value: null;
} | {
  readonly kind:
    'OrgRemoveBillingManagerAuditEntryReason.SAML_SSO_ENFORCEMENT_REQUIRES_EXTERNAL_IDENTITY';
  readonly value: null;
} | {
  readonly kind:
    'OrgRemoveBillingManagerAuditEntryReason.TWO_FACTOR_REQUIREMENT_NON_COMPLIANCE';
  readonly value: null;
};
export type OrgRemoveMemberAuditEntry = {
  /** The Node ID of the OrgRemoveMemberAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgRemoveMemberAuditEntry'];
};
export type OrgRemoveMemberAuditEntryMembershipType = {
  readonly kind: 'OrgRemoveMemberAuditEntryMembershipType.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'OrgRemoveMemberAuditEntryMembershipType.BILLING_MANAGER';
  readonly value: null;
} | {
  readonly kind: 'OrgRemoveMemberAuditEntryMembershipType.DIRECT_MEMBER';
  readonly value: null;
} | {
  readonly kind: 'OrgRemoveMemberAuditEntryMembershipType.OUTSIDE_COLLABORATOR';
  readonly value: null;
} | {
  readonly kind: 'OrgRemoveMemberAuditEntryMembershipType.SUSPENDED';
  readonly value: null;
} | {
  readonly kind: 'OrgRemoveMemberAuditEntryMembershipType.UNAFFILIATED';
  readonly value: null;
};
export type OrgRemoveMemberAuditEntryReason = {
  readonly kind:
    'OrgRemoveMemberAuditEntryReason.SAML_EXTERNAL_IDENTITY_MISSING';
  readonly value: null;
} | {
  readonly kind:
    'OrgRemoveMemberAuditEntryReason.SAML_SSO_ENFORCEMENT_REQUIRES_EXTERNAL_IDENTITY';
  readonly value: null;
} | {
  readonly kind: 'OrgRemoveMemberAuditEntryReason.TWO_FACTOR_ACCOUNT_RECOVERY';
  readonly value: null;
} | {
  readonly kind:
    'OrgRemoveMemberAuditEntryReason.TWO_FACTOR_REQUIREMENT_NON_COMPLIANCE';
  readonly value: null;
} | {
  readonly kind: 'OrgRemoveMemberAuditEntryReason.USER_ACCOUNT_DELETED';
  readonly value: null;
};
export type OrgRemoveOutsideCollaboratorAuditEntry = {
  /** The Node ID of the OrgRemoveOutsideCollaboratorAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgRemoveOutsideCollaboratorAuditEntry'];
};
export type OrgRemoveOutsideCollaboratorAuditEntryMembershipType = {
  readonly kind:
    'OrgRemoveOutsideCollaboratorAuditEntryMembershipType.BILLING_MANAGER';
  readonly value: null;
} | {
  readonly kind:
    'OrgRemoveOutsideCollaboratorAuditEntryMembershipType.OUTSIDE_COLLABORATOR';
  readonly value: null;
} | {
  readonly kind:
    'OrgRemoveOutsideCollaboratorAuditEntryMembershipType.UNAFFILIATED';
  readonly value: null;
};
export type OrgRemoveOutsideCollaboratorAuditEntryReason = {
  readonly kind:
    'OrgRemoveOutsideCollaboratorAuditEntryReason.SAML_EXTERNAL_IDENTITY_MISSING';
  readonly value: null;
} | {
  readonly kind:
    'OrgRemoveOutsideCollaboratorAuditEntryReason.TWO_FACTOR_REQUIREMENT_NON_COMPLIANCE';
  readonly value: null;
};
export type OrgRestoreMemberAuditEntry = {
  /** The Node ID of the OrgRestoreMemberAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgRestoreMemberAuditEntry'];
};
export type OrgRestoreMemberMembershipOrganizationAuditEntryData =
  OrgRestoreMemberMembershipOrganizationAuditEntryData__entity;
export type OrgRestoreMemberMembershipRepositoryAuditEntryData =
  OrgRestoreMemberMembershipRepositoryAuditEntryData__entity;
export type OrgRestoreMemberMembershipTeamAuditEntryData =
  OrgRestoreMemberMembershipTeamAuditEntryData__entity;
export type OrgUnblockUserAuditEntry = {
  /** The Node ID of the OrgUnblockUserAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgUnblockUserAuditEntry'];
};
export type OrgUpdateDefaultRepositoryPermissionAuditEntry = {
  /** The Node ID of the OrgUpdateDefaultRepositoryPermissionAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly [
    'OrgUpdateDefaultRepositoryPermissionAuditEntry',
  ];
};
export type OrgUpdateDefaultRepositoryPermissionAuditEntryPermission = {
  readonly kind:
    'OrgUpdateDefaultRepositoryPermissionAuditEntryPermission.ADMIN';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateDefaultRepositoryPermissionAuditEntryPermission.NONE';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateDefaultRepositoryPermissionAuditEntryPermission.READ';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateDefaultRepositoryPermissionAuditEntryPermission.WRITE';
  readonly value: null;
};
export type OrgUpdateMemberAuditEntry = {
  /** The Node ID of the OrgUpdateMemberAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrgUpdateMemberAuditEntry'];
};
export type OrgUpdateMemberAuditEntryPermission = {
  readonly kind: 'OrgUpdateMemberAuditEntryPermission.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'OrgUpdateMemberAuditEntryPermission.READ';
  readonly value: null;
};
export type OrgUpdateMemberRepositoryCreationPermissionAuditEntry = {
  /** The Node ID of the OrgUpdateMemberRepositoryCreationPermissionAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly [
    'OrgUpdateMemberRepositoryCreationPermissionAuditEntry',
  ];
};
export type OrgUpdateMemberRepositoryCreationPermissionAuditEntryVisibility = {
  readonly kind:
    'OrgUpdateMemberRepositoryCreationPermissionAuditEntryVisibility.ALL';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateMemberRepositoryCreationPermissionAuditEntryVisibility.INTERNAL';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateMemberRepositoryCreationPermissionAuditEntryVisibility.NONE';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateMemberRepositoryCreationPermissionAuditEntryVisibility.PRIVATE';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateMemberRepositoryCreationPermissionAuditEntryVisibility.PRIVATE_INTERNAL';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateMemberRepositoryCreationPermissionAuditEntryVisibility.PUBLIC';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateMemberRepositoryCreationPermissionAuditEntryVisibility.PUBLIC_INTERNAL';
  readonly value: null;
} | {
  readonly kind:
    'OrgUpdateMemberRepositoryCreationPermissionAuditEntryVisibility.PUBLIC_PRIVATE';
  readonly value: null;
};
export type OrgUpdateMemberRepositoryInvitationPermissionAuditEntry = {
  /** The Node ID of the OrgUpdateMemberRepositoryInvitationPermissionAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly [
    'OrgUpdateMemberRepositoryInvitationPermissionAuditEntry',
  ];
};
export type Organization = {
  /** The Node ID of the Organization object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Organization'];
};
export type OrganizationAuditEntryConnection =
  OrganizationAuditEntryConnection__entity;
export type OrganizationAuditEntryEdge = OrganizationAuditEntryEdge__entity;
export type OrganizationConnection = OrganizationConnection__entity;
export type OrganizationCopilotCodeReviewDefaultEffort =
  OrganizationCopilotCodeReviewDefaultEffort__entity;
export type OrganizationCopilotCodeReviewEffortSetting = {
  readonly kind: 'OrganizationCopilotCodeReviewEffortSetting.ADAPTIVE';
  readonly value: null;
} | {
  readonly kind: 'OrganizationCopilotCodeReviewEffortSetting.BALANCED';
  readonly value: null;
} | {
  readonly kind: 'OrganizationCopilotCodeReviewEffortSetting.INHERIT';
  readonly value: null;
} | {
  readonly kind: 'OrganizationCopilotCodeReviewEffortSetting.LITE';
  readonly value: null;
} | {
  readonly kind: 'OrganizationCopilotCodeReviewEffortSetting.MAX';
  readonly value: null;
};
export type OrganizationCopilotCodeReviewPolicy =
  OrganizationCopilotCodeReviewPolicy__entity;
export type OrganizationCopilotCodeReviewPolicyConflict = {
  readonly kind:
    'OrganizationCopilotCodeReviewPolicyConflict.POLICY_MANAGED_BY_ENTERPRISE';
  readonly value: null;
};
export type OrganizationCopilotCodeReviewPolicyManager = {
  readonly kind: 'OrganizationCopilotCodeReviewPolicyManager.ENTERPRISE';
  readonly value: null;
} | {
  readonly kind: 'OrganizationCopilotCodeReviewPolicyManager.ORGANIZATION';
  readonly value: null;
};
export type OrganizationCopilotCodeReviewPolicyState = {
  readonly kind: 'OrganizationCopilotCodeReviewPolicyState.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'OrganizationCopilotCodeReviewPolicyState.ENABLED';
  readonly value: null;
};
export type OrganizationCopilotCodeReviewRunnerConfiguration =
  OrganizationCopilotCodeReviewRunnerConfiguration__entity;
export type OrganizationCopilotCodeReviewSettings =
  OrganizationCopilotCodeReviewSettings__entity;
export type OrganizationCopilotCodeReviewSettingsConflict = {
  readonly kind:
    'OrganizationCopilotCodeReviewSettingsConflict.SETTING_NOT_EDITABLE';
  readonly value: null;
};
export type OrganizationEdge = OrganizationEdge__entity;
export type OrganizationEnterpriseOwnerConnection =
  OrganizationEnterpriseOwnerConnection__entity;
export type OrganizationEnterpriseOwnerEdge =
  OrganizationEnterpriseOwnerEdge__entity;
export type OrganizationIdentityProvider = {
  /** The Node ID of the OrganizationIdentityProvider object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrganizationIdentityProvider'];
};
export type OrganizationInvitation = {
  /** The Node ID of the OrganizationInvitation object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrganizationInvitation'];
};
export type OrganizationInvitationConnection =
  OrganizationInvitationConnection__entity;
export type OrganizationInvitationEdge = OrganizationInvitationEdge__entity;
export type OrganizationInvitationRole = {
  readonly kind: 'OrganizationInvitationRole.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'OrganizationInvitationRole.BILLING_MANAGER';
  readonly value: null;
} | {
  readonly kind: 'OrganizationInvitationRole.DIRECT_MEMBER';
  readonly value: null;
} | {
  readonly kind: 'OrganizationInvitationRole.REINSTATE';
  readonly value: null;
};
export type OrganizationInvitationSource = {
  readonly kind:
    'OrganizationInvitationSource.ENTERPRISE_ORGANIZATION_CREATION';
  readonly value: null;
} | {
  readonly kind: 'OrganizationInvitationSource.MEMBER';
  readonly value: null;
} | {
  readonly kind: 'OrganizationInvitationSource.SCIM';
  readonly value: null;
} | {
  readonly kind: 'OrganizationInvitationSource.UNKNOWN';
  readonly value: null;
};
export type OrganizationInvitationType = {
  readonly kind: 'OrganizationInvitationType.EMAIL';
  readonly value: null;
} | {
  readonly kind: 'OrganizationInvitationType.USER';
  readonly value: null;
};
export type OrganizationMemberConnection = OrganizationMemberConnection__entity;
export type OrganizationMemberEdge = OrganizationMemberEdge__entity;
export type OrganizationMemberRole = {
  readonly kind: 'OrganizationMemberRole.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMemberRole.MEMBER';
  readonly value: null;
};
export type OrganizationMembersCanCreateRepositoriesSettingValue = {
  readonly kind: 'OrganizationMembersCanCreateRepositoriesSettingValue.ALL';
  readonly value: null;
} | {
  readonly kind:
    'OrganizationMembersCanCreateRepositoriesSettingValue.DISABLED';
  readonly value: null;
} | {
  readonly kind:
    'OrganizationMembersCanCreateRepositoriesSettingValue.INTERNAL';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMembersCanCreateRepositoriesSettingValue.PRIVATE';
  readonly value: null;
};
export type OrganizationMigration = {
  /** The Node ID of the OrganizationMigration object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['OrganizationMigration'];
};
export type OrganizationMigrationState = {
  readonly kind: 'OrganizationMigrationState.FAILED';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMigrationState.FAILED_VALIDATION';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMigrationState.IN_PROGRESS';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMigrationState.NOT_STARTED';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMigrationState.PENDING_VALIDATION';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMigrationState.POST_REPO_MIGRATION';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMigrationState.PRE_REPO_MIGRATION';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMigrationState.QUEUED';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMigrationState.REPO_MIGRATION';
  readonly value: null;
} | {
  readonly kind: 'OrganizationMigrationState.SUCCEEDED';
  readonly value: null;
};
export type OrganizationOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order organizations by. */
  readonly field: OrganizationOrderField;
} & {
  readonly [nominal]: readonly ['OrganizationOrder'];
};
export type OrganizationOrderField = {
  readonly kind: 'OrganizationOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'OrganizationOrderField.LOGIN';
  readonly value: null;
};
export type OrganizationPropertyConditionTarget =
  OrganizationPropertyConditionTarget__entity;
export type OrganizationPropertyConditionTargetInput = {
  /** Array of organization properties that must not match. */
  readonly exclude: ReadonlyArray<OrganizationPropertyTargetDefinitionInput>;
  /** Array of organization properties that must match */
  readonly include: ReadonlyArray<OrganizationPropertyTargetDefinitionInput>;
} & {
  readonly [nominal]: readonly ['OrganizationPropertyConditionTargetInput'];
};
export type OrganizationPropertyTargetDefinition =
  OrganizationPropertyTargetDefinition__entity;
export type OrganizationPropertyTargetDefinitionInput = {
  /** The name of the property */
  readonly name: string;
  /** The values to match for */
  readonly propertyValues: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['OrganizationPropertyTargetDefinitionInput'];
};
export type OrganizationTeamsHovercardContext =
  OrganizationTeamsHovercardContext__entity;
export type OrganizationsHovercardContext =
  OrganizationsHovercardContext__entity;
export type Package = {
  /** The Node ID of the Package object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Package'];
};
export type PackageConnection = PackageConnection__entity;
export type PackageEdge = PackageEdge__entity;
export type PackageFile = {
  /** The Node ID of the PackageFile object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PackageFile'];
};
export type PackageFileConnection = PackageFileConnection__entity;
export type PackageFileEdge = PackageFileEdge__entity;
export type PackageFileOrder = {
  /** The direction in which to order package files by the specified field. */
  readonly direction: Option<OrderDirection>;
  /** The field in which to order package files by. */
  readonly field: Option<PackageFileOrderField>;
} & {
  readonly [nominal]: readonly ['PackageFileOrder'];
};
export type PackageFileOrderField = {
  readonly kind: 'PackageFileOrderField.CREATED_AT';
  readonly value: null;
};
export type PackageOrder = {
  /** The direction in which to order packages by the specified field. */
  readonly direction: Option<OrderDirection>;
  /** The field in which to order packages by. */
  readonly field: Option<PackageOrderField>;
} & {
  readonly [nominal]: readonly ['PackageOrder'];
};
export type PackageOrderField = {
  readonly kind: 'PackageOrderField.CREATED_AT';
  readonly value: null;
};
export type PackageStatistics = PackageStatistics__entity;
export type PackageTag = {
  /** The Node ID of the PackageTag object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PackageTag'];
};
export type PackageType = {
  readonly kind: 'PackageType.DEBIAN';
  readonly value: null;
} | {
  readonly kind: 'PackageType.DOCKER';
  readonly value: null;
} | {
  readonly kind: 'PackageType.MAVEN';
  readonly value: null;
} | {
  readonly kind: 'PackageType.NPM';
  readonly value: null;
} | {
  readonly kind: 'PackageType.NUGET';
  readonly value: null;
} | {
  readonly kind: 'PackageType.PYPI';
  readonly value: null;
} | {
  readonly kind: 'PackageType.RUBYGEMS';
  readonly value: null;
};
export type PackageVersion = {
  /** The Node ID of the PackageVersion object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PackageVersion'];
};
export type PackageVersionConnection = PackageVersionConnection__entity;
export type PackageVersionEdge = PackageVersionEdge__entity;
export type PackageVersionOrder = {
  /** The direction in which to order package versions by the specified field. */
  readonly direction: Option<OrderDirection>;
  /** The field in which to order package versions by. */
  readonly field: Option<PackageVersionOrderField>;
} & {
  readonly [nominal]: readonly ['PackageVersionOrder'];
};
export type PackageVersionOrderField = {
  readonly kind: 'PackageVersionOrderField.CREATED_AT';
  readonly value: null;
};
export type PackageVersionStatistics = PackageVersionStatistics__entity;
export type PageInfo = PageInfo__entity;
export type ParentIssueAddedEvent = {
  /** The Node ID of the ParentIssueAddedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ParentIssueAddedEvent'];
};
export type ParentIssueRemovedEvent = {
  /** The Node ID of the ParentIssueRemovedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ParentIssueRemovedEvent'];
};
export type PatchStatus = {
  readonly kind: 'PatchStatus.ADDED';
  readonly value: null;
} | {
  readonly kind: 'PatchStatus.CHANGED';
  readonly value: null;
} | {
  readonly kind: 'PatchStatus.COPIED';
  readonly value: null;
} | {
  readonly kind: 'PatchStatus.DELETED';
  readonly value: null;
} | {
  readonly kind: 'PatchStatus.MODIFIED';
  readonly value: null;
} | {
  readonly kind: 'PatchStatus.RENAMED';
  readonly value: null;
};
export type PendingAssigneeSuggestion = {
  /** The Node ID of the PendingAssigneeSuggestion object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PendingAssigneeSuggestion'];
};
export type PendingCloseSuggestion = {
  /** The Node ID of the PendingCloseSuggestion object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PendingCloseSuggestion'];
};
export type PendingFieldSuggestion = {
  /** The Node ID of the PendingFieldSuggestion object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PendingFieldSuggestion'];
};
export type PendingIssueSuggestionKind = {
  readonly kind: 'PendingIssueSuggestionKind.ASSIGNEE';
  readonly value: null;
} | {
  readonly kind: 'PendingIssueSuggestionKind.CLOSE';
  readonly value: null;
} | {
  readonly kind: 'PendingIssueSuggestionKind.FIELD';
  readonly value: null;
} | {
  readonly kind: 'PendingIssueSuggestionKind.LABEL';
  readonly value: null;
} | {
  readonly kind: 'PendingIssueSuggestionKind.TYPE';
  readonly value: null;
};
export type PendingIssueSuggestionRef = {
  /** The ID of the suggested assignee. Required when kind is ASSIGNEE. */
  readonly assigneeId: Option<string>;
  /** The ID of the suggested issue field. Required when kind is FIELD. */
  readonly issueFieldId: Option<string>;
  /** The ID of the suggested issue type. Required when kind is TYPE. */
  readonly issueTypeId: Option<string>;
  /** The kind of suggestion to apply. */
  readonly kind: PendingIssueSuggestionKind;
  /** The ID of the suggested label. Required when kind is LABEL. */
  readonly labelId: Option<string>;
} & {
  readonly [nominal]: readonly ['PendingIssueSuggestionRef'];
};
export type PendingLabelSuggestion = {
  /** The Node ID of the PendingLabelSuggestion object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PendingLabelSuggestion'];
};
export type PendingTypeSuggestion = {
  /** The Node ID of the PendingTypeSuggestion object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PendingTypeSuggestion'];
};
export type PermissionSource = PermissionSource__entity;
export type PinEnvironmentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the environment to modify */
  readonly environmentId: string;
  /** The desired state of the environment. If true, environment will be pinned. If false, it will be unpinned. */
  readonly pinned: boolean;
} & {
  readonly [nominal]: readonly ['PinEnvironmentInput'];
};
export type PinEnvironmentPayload = PinEnvironmentPayload__entity;
export type PinIssueCommentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Issue Comment to pin. Comment pinning is not supported on Pull Requests. */
  readonly issueCommentId: string;
} & {
  readonly [nominal]: readonly ['PinIssueCommentInput'];
};
export type PinIssueCommentPayload = PinIssueCommentPayload__entity;
export type PinIssueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue to be pinned */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['PinIssueInput'];
};
export type PinIssuePayload = PinIssuePayload__entity;
export type PinnableItemConnection = PinnableItemConnection__entity;
export type PinnableItemEdge = PinnableItemEdge__entity;
export type PinnableItemType = {
  readonly kind: 'PinnableItemType.GIST';
  readonly value: null;
} | {
  readonly kind: 'PinnableItemType.ISSUE';
  readonly value: null;
} | {
  readonly kind: 'PinnableItemType.ORGANIZATION';
  readonly value: null;
} | {
  readonly kind: 'PinnableItemType.PROJECT';
  readonly value: null;
} | {
  readonly kind: 'PinnableItemType.PULL_REQUEST';
  readonly value: null;
} | {
  readonly kind: 'PinnableItemType.REPOSITORY';
  readonly value: null;
} | {
  readonly kind: 'PinnableItemType.TEAM';
  readonly value: null;
} | {
  readonly kind: 'PinnableItemType.USER';
  readonly value: null;
};
export type PinnedDiscussion = {
  /** The Node ID of the PinnedDiscussion object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PinnedDiscussion'];
};
export type PinnedDiscussionConnection = PinnedDiscussionConnection__entity;
export type PinnedDiscussionEdge = PinnedDiscussionEdge__entity;
export type PinnedDiscussionGradient = {
  readonly kind: 'PinnedDiscussionGradient.BLUE_MINT';
  readonly value: null;
} | {
  readonly kind: 'PinnedDiscussionGradient.BLUE_PURPLE';
  readonly value: null;
} | {
  readonly kind: 'PinnedDiscussionGradient.PINK_BLUE';
  readonly value: null;
} | {
  readonly kind: 'PinnedDiscussionGradient.PURPLE_CORAL';
  readonly value: null;
} | {
  readonly kind: 'PinnedDiscussionGradient.RED_ORANGE';
  readonly value: null;
};
export type PinnedDiscussionPattern = {
  readonly kind: 'PinnedDiscussionPattern.CHEVRON_UP';
  readonly value: null;
} | {
  readonly kind: 'PinnedDiscussionPattern.DOT';
  readonly value: null;
} | {
  readonly kind: 'PinnedDiscussionPattern.DOT_FILL';
  readonly value: null;
} | {
  readonly kind: 'PinnedDiscussionPattern.HEART_FILL';
  readonly value: null;
} | {
  readonly kind: 'PinnedDiscussionPattern.PLUS';
  readonly value: null;
} | {
  readonly kind: 'PinnedDiscussionPattern.ZAP';
  readonly value: null;
};
export type PinnedEnvironment = {
  /** The Node ID of the PinnedEnvironment object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PinnedEnvironment'];
};
export type PinnedEnvironmentConnection = PinnedEnvironmentConnection__entity;
export type PinnedEnvironmentEdge = PinnedEnvironmentEdge__entity;
export type PinnedEnvironmentOrder = {
  /** The direction in which to order pinned environments by the specified field. */
  readonly direction: OrderDirection;
  /** The field to order pinned environments by. */
  readonly field: PinnedEnvironmentOrderField;
} & {
  readonly [nominal]: readonly ['PinnedEnvironmentOrder'];
};
export type PinnedEnvironmentOrderField = {
  readonly kind: 'PinnedEnvironmentOrderField.POSITION';
  readonly value: null;
};
export type PinnedEvent = {
  /** The Node ID of the PinnedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PinnedEvent'];
};
export type PinnedIssue = {
  /** The Node ID of the PinnedIssue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PinnedIssue'];
};
export type PinnedIssueComment = {
  /** The Node ID of the PinnedIssueComment object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PinnedIssueComment'];
};
export type PinnedIssueConnection = PinnedIssueConnection__entity;
export type PinnedIssueEdge = PinnedIssueEdge__entity;
export type PinnedIssueFieldOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order pinned issue fields by. */
  readonly field: PinnedIssueFieldOrderField;
} & {
  readonly [nominal]: readonly ['PinnedIssueFieldOrder'];
};
export type PinnedIssueFieldOrderField = {
  readonly kind: 'PinnedIssueFieldOrderField.POSITION';
  readonly value: null;
};
export type PlanningStatus = {
  /** The Node ID of the PlanningStatus object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PlanningStatus'];
};
export type PlanningStatusCategory = PlanningStatusCategory__entity;
export type PlanningStatusConnection = PlanningStatusConnection__entity;
export type PlanningStatusEdge = PlanningStatusEdge__entity;
export type PrivateRepositoryForkingDisableAuditEntry = {
  /** The Node ID of the PrivateRepositoryForkingDisableAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PrivateRepositoryForkingDisableAuditEntry'];
};
export type PrivateRepositoryForkingEnableAuditEntry = {
  /** The Node ID of the PrivateRepositoryForkingEnableAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PrivateRepositoryForkingEnableAuditEntry'];
};
export type ProfileItemShowcase = ProfileItemShowcase__entity;
export type Project = {
  /** The Node ID of the Project object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Project'];
};
export type ProjectCard = {
  /** The Node ID of the ProjectCard object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectCard'];
};
export type ProjectCardArchivedState = {
  readonly kind: 'ProjectCardArchivedState.ARCHIVED';
  readonly value: null;
} | {
  readonly kind: 'ProjectCardArchivedState.NOT_ARCHIVED';
  readonly value: null;
};
export type ProjectCardConnection = ProjectCardConnection__entity;
export type ProjectCardEdge = ProjectCardEdge__entity;
export type ProjectCardImport = {
  /** The issue or pull request number. */
  readonly number: number;
  /** Repository name with owner (owner/repository). */
  readonly repository: string;
} & {
  readonly [nominal]: readonly ['ProjectCardImport'];
};
export type ProjectCardState = {
  readonly kind: 'ProjectCardState.CONTENT_ONLY';
  readonly value: null;
} | {
  readonly kind: 'ProjectCardState.NOTE_ONLY';
  readonly value: null;
} | {
  readonly kind: 'ProjectCardState.REDACTED';
  readonly value: null;
};
export type ProjectColumn = {
  /** The Node ID of the ProjectColumn object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectColumn'];
};
export type ProjectColumnConnection = ProjectColumnConnection__entity;
export type ProjectColumnEdge = ProjectColumnEdge__entity;
export type ProjectColumnImport = {
  /** The name of the column. */
  readonly columnName: string;
  /** A list of issues and pull requests in the column. */
  readonly issues: Option<ReadonlyArray<ProjectCardImport>>;
  /** The position of the column, starting from 0. */
  readonly position: number;
} & {
  readonly [nominal]: readonly ['ProjectColumnImport'];
};
export type ProjectColumnPurpose = {
  readonly kind: 'ProjectColumnPurpose.DONE';
  readonly value: null;
} | {
  readonly kind: 'ProjectColumnPurpose.IN_PROGRESS';
  readonly value: null;
} | {
  readonly kind: 'ProjectColumnPurpose.TODO';
  readonly value: null;
};
export type ProjectConnection = ProjectConnection__entity;
export type ProjectEdge = ProjectEdge__entity;
export type ProjectOrder = {
  /** The direction in which to order projects by the specified field. */
  readonly direction: OrderDirection;
  /** The field in which to order projects by. */
  readonly field: ProjectOrderField;
} & {
  readonly [nominal]: readonly ['ProjectOrder'];
};
export type ProjectOrderField = {
  readonly kind: 'ProjectOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'ProjectOrderField.NAME';
  readonly value: null;
} | {
  readonly kind: 'ProjectOrderField.UPDATED_AT';
  readonly value: null;
};
export type ProjectProgress = ProjectProgress__entity;
export type ProjectState = {
  readonly kind: 'ProjectState.CLOSED';
  readonly value: null;
} | {
  readonly kind: 'ProjectState.OPEN';
  readonly value: null;
};
export type ProjectTemplate = {
  readonly kind: 'ProjectTemplate.AUTOMATED_KANBAN_V2';
  readonly value: null;
} | {
  readonly kind: 'ProjectTemplate.AUTOMATED_REVIEWS_KANBAN';
  readonly value: null;
} | {
  readonly kind: 'ProjectTemplate.BASIC_KANBAN';
  readonly value: null;
} | {
  readonly kind: 'ProjectTemplate.BUG_TRIAGE';
  readonly value: null;
};
export type ProjectV2 = {
  /** The Node ID of the ProjectV2 object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2'];
};
export type ProjectV2ActorConnection = ProjectV2ActorConnection__entity;
export type ProjectV2ActorEdge = ProjectV2ActorEdge__entity;
export type ProjectV2Collaborator = {
  /** The role to grant the collaborator */
  readonly role: ProjectV2Roles;
  /** The ID of the team as a collaborator. */
  readonly teamId: Option<string>;
  /** The ID of the user as a collaborator. */
  readonly userId: Option<string>;
} & {
  readonly [nominal]: readonly ['ProjectV2Collaborator'];
};
export type ProjectV2Connection = ProjectV2Connection__entity;
export type ProjectV2CustomFieldType = {
  readonly kind: 'ProjectV2CustomFieldType.DATE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2CustomFieldType.ITERATION';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2CustomFieldType.MULTI_SELECT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2CustomFieldType.NUMBER';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2CustomFieldType.SINGLE_SELECT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2CustomFieldType.TEXT';
  readonly value: null;
};
export type ProjectV2Edge = ProjectV2Edge__entity;
export type ProjectV2Field = {
  /** The Node ID of the ProjectV2Field object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2Field'];
};
export type ProjectV2FieldConfigurationConnection =
  ProjectV2FieldConfigurationConnection__entity;
export type ProjectV2FieldConfigurationEdge =
  ProjectV2FieldConfigurationEdge__entity;
export type ProjectV2FieldConnection = ProjectV2FieldConnection__entity;
export type ProjectV2FieldEdge = ProjectV2FieldEdge__entity;
export type ProjectV2FieldOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order the project v2 fields by. */
  readonly field: ProjectV2FieldOrderField;
} & {
  readonly [nominal]: readonly ['ProjectV2FieldOrder'];
};
export type ProjectV2FieldOrderField = {
  readonly kind: 'ProjectV2FieldOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldOrderField.NAME';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldOrderField.POSITION';
  readonly value: null;
};
export type ProjectV2FieldType = {
  readonly kind: 'ProjectV2FieldType.ASSIGNEES';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.CLOSED';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.CREATED';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.DATE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.ISSUE_TYPE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.ITERATION';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.LABELS';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.LINKED_PULL_REQUESTS';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.MILESTONE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.MULTI_SELECT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.NUMBER';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.PARENT_ISSUE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.REPOSITORY';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.REVIEWERS';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.SINGLE_SELECT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.SUB_ISSUES_PROGRESS';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.TEXT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.TITLE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.TRACKED_BY';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.TRACKS';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2FieldType.UPDATED';
  readonly value: null;
};
export type ProjectV2Filters = {
  /** List project v2 filtered by the state given. */
  readonly state: Option<ProjectV2State>;
} & {
  readonly [nominal]: readonly ['ProjectV2Filters'];
};
export type ProjectV2Item = {
  /** The Node ID of the ProjectV2Item object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2Item'];
};
export type ProjectV2ItemArchivedState = {
  readonly kind: 'ProjectV2ItemArchivedState.ARCHIVED';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2ItemArchivedState.NOT_ARCHIVED';
  readonly value: null;
};
export type ProjectV2ItemConnection = ProjectV2ItemConnection__entity;
export type ProjectV2ItemEdge = ProjectV2ItemEdge__entity;
export type ProjectV2ItemFieldDateValue = {
  /** The Node ID of the ProjectV2ItemFieldDateValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2ItemFieldDateValue'];
};
export type ProjectV2ItemFieldIterationValue = {
  /** The Node ID of the ProjectV2ItemFieldIterationValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2ItemFieldIterationValue'];
};
export type ProjectV2ItemFieldLabelValue = ProjectV2ItemFieldLabelValue__entity;
export type ProjectV2ItemFieldMilestoneValue =
  ProjectV2ItemFieldMilestoneValue__entity;
export type ProjectV2ItemFieldMultiSelectValue = {
  /** The Node ID of the ProjectV2ItemFieldMultiSelectValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2ItemFieldMultiSelectValue'];
};
export type ProjectV2ItemFieldNumberValue = {
  /** The Node ID of the ProjectV2ItemFieldNumberValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2ItemFieldNumberValue'];
};
export type ProjectV2ItemFieldPullRequestValue =
  ProjectV2ItemFieldPullRequestValue__entity;
export type ProjectV2ItemFieldRepositoryValue =
  ProjectV2ItemFieldRepositoryValue__entity;
export type ProjectV2ItemFieldReviewerValue =
  ProjectV2ItemFieldReviewerValue__entity;
export type ProjectV2ItemFieldSingleSelectValue = {
  /** The Node ID of the ProjectV2ItemFieldSingleSelectValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2ItemFieldSingleSelectValue'];
};
export type ProjectV2ItemFieldTextValue = {
  /** The Node ID of the ProjectV2ItemFieldTextValue object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2ItemFieldTextValue'];
};
export type ProjectV2ItemFieldUserValue = ProjectV2ItemFieldUserValue__entity;
export type ProjectV2ItemFieldValueConnection =
  ProjectV2ItemFieldValueConnection__entity;
export type ProjectV2ItemFieldValueEdge = ProjectV2ItemFieldValueEdge__entity;
export type ProjectV2ItemFieldValueOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order the project v2 item field values by. */
  readonly field: ProjectV2ItemFieldValueOrderField;
} & {
  readonly [nominal]: readonly ['ProjectV2ItemFieldValueOrder'];
};
export type ProjectV2ItemFieldValueOrderField = {
  readonly kind: 'ProjectV2ItemFieldValueOrderField.POSITION';
  readonly value: null;
};
export type ProjectV2ItemIssueFieldValue = ProjectV2ItemIssueFieldValue__entity;
export type ProjectV2ItemOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order the project v2 items by. */
  readonly field: ProjectV2ItemOrderField;
} & {
  readonly [nominal]: readonly ['ProjectV2ItemOrder'];
};
export type ProjectV2ItemOrderField = {
  readonly kind: 'ProjectV2ItemOrderField.POSITION';
  readonly value: null;
};
export type ProjectV2ItemStatusChangedEvent = {
  /** The Node ID of the ProjectV2ItemStatusChangedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2ItemStatusChangedEvent'];
};
export type ProjectV2ItemType = {
  readonly kind: 'ProjectV2ItemType.DRAFT_ISSUE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2ItemType.ISSUE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2ItemType.PULL_REQUEST';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2ItemType.REDACTED';
  readonly value: null;
};
export type ProjectV2IterationField = {
  /** The Node ID of the ProjectV2IterationField object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2IterationField'];
};
export type ProjectV2IterationFieldConfiguration =
  ProjectV2IterationFieldConfiguration__entity;
export type ProjectV2IterationFieldIteration =
  ProjectV2IterationFieldIteration__entity;
export type ProjectV2MultiSelectField = {
  /** The Node ID of the ProjectV2MultiSelectField object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2MultiSelectField'];
};
export type ProjectV2MultiSelectFieldOption =
  ProjectV2MultiSelectFieldOption__entity;
export type ProjectV2MultiSelectFieldOptionInput = {
  /** The display color of the option */
  readonly color: ProjectV2SingleSelectFieldOptionColor;
  /** The description text of the option */
  readonly description: string;
  /**
   * The ID of an existing multi select option. Include this to preserve the
   * option's identity during updates, preventing item field values from being cleared.
   */
  readonly id: Option<string>;
  /** The name of the option */
  readonly name: string;
} & {
  readonly [nominal]: readonly ['ProjectV2MultiSelectFieldOptionInput'];
};
export type ProjectV2Order = {
  /** The direction in which to order projects by the specified field. */
  readonly direction: OrderDirection;
  /** The field in which to order projects by. */
  readonly field: ProjectV2OrderField;
} & {
  readonly [nominal]: readonly ['ProjectV2Order'];
};
export type ProjectV2OrderField = {
  readonly kind: 'ProjectV2OrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2OrderField.NUMBER';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2OrderField.TITLE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2OrderField.UPDATED_AT';
  readonly value: null;
};
export type ProjectV2PermissionLevel = {
  readonly kind: 'ProjectV2PermissionLevel.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2PermissionLevel.READ';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2PermissionLevel.WRITE';
  readonly value: null;
};
export type ProjectV2Roles = {
  readonly kind: 'ProjectV2Roles.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2Roles.NONE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2Roles.READER';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2Roles.WRITER';
  readonly value: null;
};
export type ProjectV2SingleSelectField = {
  /** The Node ID of the ProjectV2SingleSelectField object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2SingleSelectField'];
};
export type ProjectV2SingleSelectFieldOption =
  ProjectV2SingleSelectFieldOption__entity;
export type ProjectV2SingleSelectFieldOptionColor = {
  readonly kind: 'ProjectV2SingleSelectFieldOptionColor.BLUE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2SingleSelectFieldOptionColor.GRAY';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2SingleSelectFieldOptionColor.GREEN';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2SingleSelectFieldOptionColor.ORANGE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2SingleSelectFieldOptionColor.PINK';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2SingleSelectFieldOptionColor.PURPLE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2SingleSelectFieldOptionColor.RED';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2SingleSelectFieldOptionColor.YELLOW';
  readonly value: null;
};
export type ProjectV2SingleSelectFieldOptionInput = {
  /** The display color of the option */
  readonly color: ProjectV2SingleSelectFieldOptionColor;
  /** The description text of the option */
  readonly description: string;
  /**
   * The ID of an existing single select option. Include this to preserve the
   * option's identity during updates, preventing item field values from being cleared.
   */
  readonly id: Option<string>;
  /** The name of the option */
  readonly name: string;
} & {
  readonly [nominal]: readonly ['ProjectV2SingleSelectFieldOptionInput'];
};
export type ProjectV2SortBy = ProjectV2SortBy__entity;
export type ProjectV2SortByConnection = ProjectV2SortByConnection__entity;
export type ProjectV2SortByEdge = ProjectV2SortByEdge__entity;
export type ProjectV2SortByField = ProjectV2SortByField__entity;
export type ProjectV2SortByFieldConnection =
  ProjectV2SortByFieldConnection__entity;
export type ProjectV2SortByFieldEdge = ProjectV2SortByFieldEdge__entity;
export type ProjectV2State = {
  readonly kind: 'ProjectV2State.CLOSED';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2State.OPEN';
  readonly value: null;
};
export type ProjectV2StatusOrder = {
  /** The direction in which to order nodes. */
  readonly direction: OrderDirection;
  /** The field by which to order nodes. */
  readonly field: ProjectV2StatusUpdateOrderField;
} & {
  readonly [nominal]: readonly ['ProjectV2StatusOrder'];
};
export type ProjectV2StatusUpdate = {
  /** The Node ID of the ProjectV2StatusUpdate object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2StatusUpdate'];
};
export type ProjectV2StatusUpdateConnection =
  ProjectV2StatusUpdateConnection__entity;
export type ProjectV2StatusUpdateEdge = ProjectV2StatusUpdateEdge__entity;
export type ProjectV2StatusUpdateOrderField = {
  readonly kind: 'ProjectV2StatusUpdateOrderField.CREATED_AT';
  readonly value: null;
};
export type ProjectV2StatusUpdateStatus = {
  readonly kind: 'ProjectV2StatusUpdateStatus.AT_RISK';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2StatusUpdateStatus.COMPLETE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2StatusUpdateStatus.INACTIVE';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2StatusUpdateStatus.OFF_TRACK';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2StatusUpdateStatus.ON_TRACK';
  readonly value: null;
};
export type ProjectV2View = {
  /** The Node ID of the ProjectV2View object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2View'];
};
export type ProjectV2ViewConfiguration = ProjectV2ViewConfiguration__entity;
export type ProjectV2ViewConfigurationInput = {
  /** The ordered IDs of the fields visible in the view. */
  readonly visibleFieldIds: Type1__Option;
} & {
  readonly [nominal]: readonly ['ProjectV2ViewConfigurationInput'];
};
export type ProjectV2ViewConnection = ProjectV2ViewConnection__entity;
export type ProjectV2ViewEdge = ProjectV2ViewEdge__entity;
export type ProjectV2ViewLayout = {
  readonly kind: 'ProjectV2ViewLayout.BOARD_LAYOUT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2ViewLayout.ROADMAP_LAYOUT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2ViewLayout.TABLE_LAYOUT';
  readonly value: null;
};
export type ProjectV2ViewOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order the project v2 views by. */
  readonly field: ProjectV2ViewOrderField;
} & {
  readonly [nominal]: readonly ['ProjectV2ViewOrder'];
};
export type ProjectV2ViewOrderField = {
  readonly kind: 'ProjectV2ViewOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2ViewOrderField.NAME';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2ViewOrderField.POSITION';
  readonly value: null;
};
export type ProjectV2Workflow = {
  /** The Node ID of the ProjectV2Workflow object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ProjectV2Workflow'];
};
export type ProjectV2WorkflowConnection = ProjectV2WorkflowConnection__entity;
export type ProjectV2WorkflowEdge = ProjectV2WorkflowEdge__entity;
export type ProjectV2WorkflowOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order the project v2 workflows by. */
  readonly field: ProjectV2WorkflowsOrderField;
} & {
  readonly [nominal]: readonly ['ProjectV2WorkflowOrder'];
};
export type ProjectV2WorkflowsOrderField = {
  readonly kind: 'ProjectV2WorkflowsOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2WorkflowsOrderField.NAME';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2WorkflowsOrderField.NUMBER';
  readonly value: null;
} | {
  readonly kind: 'ProjectV2WorkflowsOrderField.UPDATED_AT';
  readonly value: null;
};
export type PromoteRepositoryCustomPropertyInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the repository custom property to be promoted. */
  readonly repositoryCustomPropertyId: string;
} & {
  readonly [nominal]: readonly ['PromoteRepositoryCustomPropertyInput'];
};
export type PromoteRepositoryCustomPropertyPayload =
  PromoteRepositoryCustomPropertyPayload__entity;
export type PropertyTargetDefinition = PropertyTargetDefinition__entity;
export type PropertyTargetDefinitionInput = {
  /** The name of the property */
  readonly name: string;
  /** The values to match for */
  readonly propertyValues: ReadonlyArray<string>;
  /** The source of the property. Choose 'custom' or 'system'. Defaults to 'custom' if not specified */
  readonly source: Option<string>;
} & {
  readonly [nominal]: readonly ['PropertyTargetDefinitionInput'];
};
export type PublicKey = {
  /** The Node ID of the PublicKey object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PublicKey'];
};
export type PublicKeyConnection = PublicKeyConnection__entity;
export type PublicKeyEdge = PublicKeyEdge__entity;
export type PublishSponsorsTierInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the draft tier to publish. */
  readonly tierId: string;
} & {
  readonly [nominal]: readonly ['PublishSponsorsTierInput'];
};
export type PublishSponsorsTierPayload = PublishSponsorsTierPayload__entity;
export type PullRequest = {
  /** The Node ID of the PullRequest object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PullRequest'];
};
export type PullRequestAllowedMergeMethods = {
  readonly kind: 'PullRequestAllowedMergeMethods.MERGE';
  readonly value: null;
} | {
  readonly kind: 'PullRequestAllowedMergeMethods.REBASE';
  readonly value: null;
} | {
  readonly kind: 'PullRequestAllowedMergeMethods.SQUASH';
  readonly value: null;
};
export type PullRequestBranchUpdateMethod = {
  readonly kind: 'PullRequestBranchUpdateMethod.MERGE';
  readonly value: null;
} | {
  readonly kind: 'PullRequestBranchUpdateMethod.REBASE';
  readonly value: null;
};
export type PullRequestChangedFile = PullRequestChangedFile__entity;
export type PullRequestChangedFileConnection =
  PullRequestChangedFileConnection__entity;
export type PullRequestChangedFileEdge = PullRequestChangedFileEdge__entity;
export type PullRequestCommit = {
  /** The Node ID of the PullRequestCommit object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PullRequestCommit'];
};
export type PullRequestCommitCommentThread = {
  /** The Node ID of the PullRequestCommitCommentThread object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PullRequestCommitCommentThread'];
};
export type PullRequestCommitConnection = PullRequestCommitConnection__entity;
export type PullRequestCommitEdge = PullRequestCommitEdge__entity;
export type PullRequestConnection = PullRequestConnection__entity;
export type PullRequestContributionsByRepository =
  PullRequestContributionsByRepository__entity;
export type PullRequestCreationCapConfig = PullRequestCreationCapConfig__entity;
export type PullRequestCreationPolicy = {
  readonly kind: 'PullRequestCreationPolicy.ALL';
  readonly value: null;
} | {
  readonly kind: 'PullRequestCreationPolicy.COLLABORATORS_ONLY';
  readonly value: null;
};
export type PullRequestEdge = PullRequestEdge__entity;
export type PullRequestMergeMethod = {
  readonly kind: 'PullRequestMergeMethod.MERGE';
  readonly value: null;
} | {
  readonly kind: 'PullRequestMergeMethod.REBASE';
  readonly value: null;
} | {
  readonly kind: 'PullRequestMergeMethod.SQUASH';
  readonly value: null;
};
export type PullRequestOrder = {
  /** The direction in which to order pull requests by the specified field. */
  readonly direction: OrderDirection;
  /** The field in which to order pull requests by. */
  readonly field: PullRequestOrderField;
} & {
  readonly [nominal]: readonly ['PullRequestOrder'];
};
export type PullRequestOrderField = {
  readonly kind: 'PullRequestOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestOrderField.UPDATED_AT';
  readonly value: null;
};
export type PullRequestParameters = PullRequestParameters__entity;
export type PullRequestParametersInput = {
  /**
   * Array of allowed merge methods. Allowed values include `merge`, `squash`, and
   * `rebase`. At least one option must be enabled.
   */
  readonly allowedMergeMethods: Option<
    ReadonlyArray<PullRequestAllowedMergeMethods>
  >;
  /** New, reviewable commits pushed will dismiss previous pull request review approvals. */
  readonly dismissStaleReviewsOnPush: boolean;
  /** Specify people, teams, or apps allowed to dismiss pull request reviews. */
  readonly dismissalRestriction: Option<DismissalRestrictionInput>;
  /** Require an approving review in pull requests that modify files that have a designated code owner. */
  readonly requireCodeOwnerReview: boolean;
  /**
   * When Copilot opens a pull request without a human collaborator, require one
   * more approving review if a non-zero approval count is required.
   */
  readonly requireExtraApprovalForUnattributedChanges: Option<boolean>;
  /** Whether the most recent reviewable push must be approved by someone other than the person who pushed it. */
  readonly requireLastPushApproval: boolean;
  /** The number of approving reviews that are required before a pull request can be merged. */
  readonly requiredApprovingReviewCount: number;
  /** All conversations on code must be resolved before a pull request can be merged. */
  readonly requiredReviewThreadResolution: boolean;
  /**
   * A collection of reviewers and associated file patterns. Each reviewer has a
   * list of file patterns which determine the files that reviewer is required to review.
   */
  readonly requiredReviewers: Option<
    ReadonlyArray<RequiredReviewerConfigurationInput>
  >;
} & {
  readonly [nominal]: readonly ['PullRequestParametersInput'];
};
export type PullRequestReview = {
  /** The Node ID of the PullRequestReview object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PullRequestReview'];
};
export type PullRequestReviewComment = {
  /** The Node ID of the PullRequestReviewComment object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PullRequestReviewComment'];
};
export type PullRequestReviewCommentConnection =
  PullRequestReviewCommentConnection__entity;
export type PullRequestReviewCommentEdge = PullRequestReviewCommentEdge__entity;
export type PullRequestReviewCommentState = {
  readonly kind: 'PullRequestReviewCommentState.PENDING';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewCommentState.SUBMITTED';
  readonly value: null;
};
export type PullRequestReviewConnection = PullRequestReviewConnection__entity;
export type PullRequestReviewContributionsByRepository =
  PullRequestReviewContributionsByRepository__entity;
export type PullRequestReviewDecision = {
  readonly kind: 'PullRequestReviewDecision.APPROVED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewDecision.CHANGES_REQUESTED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewDecision.REVIEW_REQUIRED';
  readonly value: null;
};
export type PullRequestReviewEdge = PullRequestReviewEdge__entity;
export type PullRequestReviewEvent = {
  readonly kind: 'PullRequestReviewEvent.APPROVE';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewEvent.COMMENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewEvent.DISMISS';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewEvent.REQUEST_CHANGES';
  readonly value: null;
};
export type PullRequestReviewState = {
  readonly kind: 'PullRequestReviewState.APPROVED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewState.CHANGES_REQUESTED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewState.COMMENTED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewState.DISMISSED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewState.PENDING';
  readonly value: null;
};
export type PullRequestReviewThread = {
  /** The Node ID of the PullRequestReviewThread object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PullRequestReviewThread'];
};
export type PullRequestReviewThreadConnection =
  PullRequestReviewThreadConnection__entity;
export type PullRequestReviewThreadEdge = PullRequestReviewThreadEdge__entity;
export type PullRequestReviewThreadResolutionReason = {
  readonly kind: 'PullRequestReviewThreadResolutionReason.ADDRESSED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewThreadResolutionReason.INVALID';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewThreadResolutionReason.WONT_FIX';
  readonly value: null;
};
export type PullRequestReviewThreadSubjectType = {
  readonly kind: 'PullRequestReviewThreadSubjectType.FILE';
  readonly value: null;
} | {
  readonly kind: 'PullRequestReviewThreadSubjectType.LINE';
  readonly value: null;
};
export type PullRequestRevisionMarker = PullRequestRevisionMarker__entity;
export type PullRequestStack = {
  /** The Node ID of the PullRequestStack object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PullRequestStack'];
};
export type PullRequestStackEntry = {
  /** The Node ID of the PullRequestStackEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PullRequestStackEntry'];
};
export type PullRequestStackEntryConnection =
  PullRequestStackEntryConnection__entity;
export type PullRequestStackEntryEdge = PullRequestStackEntryEdge__entity;
export type PullRequestState = {
  readonly kind: 'PullRequestState.CLOSED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestState.MERGED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestState.OPEN';
  readonly value: null;
};
export type PullRequestTemplate = PullRequestTemplate__entity;
export type PullRequestThread = {
  /** The Node ID of the PullRequestThread object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PullRequestThread'];
};
export type PullRequestTimelineConnection =
  PullRequestTimelineConnection__entity;
export type PullRequestTimelineItemEdge = PullRequestTimelineItemEdge__entity;
export type PullRequestTimelineItemsConnection =
  PullRequestTimelineItemsConnection__entity;
export type PullRequestTimelineItemsEdge = PullRequestTimelineItemsEdge__entity;
export type PullRequestTimelineItemsItemType = {
  readonly kind: 'PullRequestTimelineItemsItemType.ADDED_TO_MERGE_QUEUE_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ADDED_TO_PROJECT_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ADDED_TO_PROJECT_V2_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ADDED_TO_STACK_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ARCHIVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ASSIGNED_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.AUTOMATIC_BASE_CHANGE_FAILED_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.AUTOMATIC_BASE_CHANGE_SUCCEEDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.AUTO_MERGE_DISABLED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.AUTO_MERGE_ENABLED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.AUTO_REBASE_ENABLED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.AUTO_SQUASH_ENABLED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.BASE_REF_CHANGED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.BASE_REF_DELETED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.BASE_REF_FORCE_PUSHED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.BLOCKED_BY_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.BLOCKED_BY_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.BLOCKING_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.BLOCKING_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.CLOSED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.COMMENT_DELETED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.CONNECTED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.CONVERTED_FROM_DRAFT_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.CONVERTED_NOTE_TO_ISSUE_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.CONVERTED_TO_DISCUSSION_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.CONVERT_TO_DRAFT_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.CROSS_REFERENCED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.DEMILESTONED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.DEPLOYED_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.DEPLOYMENT_ENVIRONMENT_CHANGED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.DISCONNECTED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.HEAD_REF_DELETED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.HEAD_REF_FORCE_PUSHED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.HEAD_REF_RESTORED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ISSUE_COMMENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ISSUE_COMMENT_PINNED_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.ISSUE_COMMENT_UNPINNED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ISSUE_FIELD_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ISSUE_FIELD_CHANGED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ISSUE_FIELD_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ISSUE_TYPE_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ISSUE_TYPE_CHANGED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.ISSUE_TYPE_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.LABELED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.LOCKED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.MARKED_AS_DUPLICATE_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.MENTIONED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.MERGED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.MILESTONED_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.MOVED_COLUMNS_IN_PROJECT_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.PARENT_ISSUE_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.PARENT_ISSUE_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.PINNED_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.PROJECT_V2_ITEM_STATUS_CHANGED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.PULL_REQUEST_COMMIT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.PULL_REQUEST_COMMIT_COMMENT_THREAD';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.PULL_REQUEST_REVIEW';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.PULL_REQUEST_REVIEW_THREAD';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.PULL_REQUEST_REVISION_MARKER';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.READY_FOR_REVIEW_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.REFERENCED_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.REMOVED_FROM_MERGE_QUEUE_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.REMOVED_FROM_PROJECT_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.REMOVED_FROM_PROJECT_V2_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.REMOVED_FROM_STACK_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.RENAMED_TITLE_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.REOPENED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.REVIEW_DISMISSED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.REVIEW_REQUESTED_EVENT';
  readonly value: null;
} | {
  readonly kind:
    'PullRequestTimelineItemsItemType.REVIEW_REQUEST_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.SUBSCRIBED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.SUB_ISSUE_ADDED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.SUB_ISSUE_REMOVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.TRANSFERRED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.UNARCHIVED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.UNASSIGNED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.UNLABELED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.UNLOCKED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.UNMARKED_AS_DUPLICATE_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.UNPINNED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.UNSUBSCRIBED_EVENT';
  readonly value: null;
} | {
  readonly kind: 'PullRequestTimelineItemsItemType.USER_BLOCKED_EVENT';
  readonly value: null;
};
export type PullRequestUpdateState = {
  readonly kind: 'PullRequestUpdateState.CLOSED';
  readonly value: null;
} | {
  readonly kind: 'PullRequestUpdateState.OPEN';
  readonly value: null;
};
export type Push = {
  /** The Node ID of the Push object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Push'];
};
export type PushAllowance = {
  /** The Node ID of the PushAllowance object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['PushAllowance'];
};
export type PushAllowanceConnection = PushAllowanceConnection__entity;
export type PushAllowanceEdge = PushAllowanceEdge__entity;
export type Query = {
  /** ID of the object. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Query'];
};
export type RateLimit = RateLimit__entity;
export type ReactingUserConnection = ReactingUserConnection__entity;
export type ReactingUserEdge = ReactingUserEdge__entity;
export type Reaction = {
  /** The Node ID of the Reaction object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Reaction'];
};
export type ReactionConnection = ReactionConnection__entity;
export type ReactionContent = {
  readonly kind: 'ReactionContent.CONFUSED';
  readonly value: null;
} | {
  readonly kind: 'ReactionContent.EYES';
  readonly value: null;
} | {
  readonly kind: 'ReactionContent.HEART';
  readonly value: null;
} | {
  readonly kind: 'ReactionContent.HOORAY';
  readonly value: null;
} | {
  readonly kind: 'ReactionContent.LAUGH';
  readonly value: null;
} | {
  readonly kind: 'ReactionContent.ROCKET';
  readonly value: null;
} | {
  readonly kind: 'ReactionContent.THUMBS_DOWN';
  readonly value: null;
} | {
  readonly kind: 'ReactionContent.THUMBS_UP';
  readonly value: null;
};
export type ReactionEdge = ReactionEdge__entity;
export type ReactionGroup = ReactionGroup__entity;
export type ReactionOrder = {
  /** The direction in which to order reactions by the specified field. */
  readonly direction: OrderDirection;
  /** The field in which to order reactions by. */
  readonly field: ReactionOrderField;
} & {
  readonly [nominal]: readonly ['ReactionOrder'];
};
export type ReactionOrderField = {
  readonly kind: 'ReactionOrderField.CREATED_AT';
  readonly value: null;
};
export type ReactorConnection = ReactorConnection__entity;
export type ReactorEdge = ReactorEdge__entity;
export type ReadyForReviewEvent = {
  /** The Node ID of the ReadyForReviewEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ReadyForReviewEvent'];
};
export type Ref = {
  /** The Node ID of the Ref object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Ref'];
};
export type RefConnection = RefConnection__entity;
export type RefEdge = RefEdge__entity;
export type RefNameConditionTarget = RefNameConditionTarget__entity;
export type RefNameConditionTargetInput = {
  /** Array of ref names or patterns to exclude. The condition will not pass if any of these patterns match. */
  readonly exclude: ReadonlyArray<string>;
  /**
   * Array of ref names or patterns to include. One of these patterns must match
   * for the condition to pass. Also accepts `~DEFAULT_BRANCH` to include the
   * default branch or `~ALL` to include all branches.
   */
  readonly include: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['RefNameConditionTargetInput'];
};
export type RefOrder = {
  /** The direction in which to order refs by the specified field. */
  readonly direction: OrderDirection;
  /** The field in which to order refs by. */
  readonly field: RefOrderField;
} & {
  readonly [nominal]: readonly ['RefOrder'];
};
export type RefOrderField = {
  readonly kind: 'RefOrderField.ALPHABETICAL';
  readonly value: null;
} | {
  readonly kind: 'RefOrderField.TAG_COMMIT_DATE';
  readonly value: null;
};
export type RefUpdateRule = RefUpdateRule__entity;
export type ReferencedEvent = {
  /** The Node ID of the ReferencedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ReferencedEvent'];
};
export type RegenerateEnterpriseIdentityProviderRecoveryCodesInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set an identity provider. */
  readonly enterpriseId: string;
} & {
  readonly [nominal]: readonly [
    'RegenerateEnterpriseIdentityProviderRecoveryCodesInput',
  ];
};
export type RegenerateEnterpriseIdentityProviderRecoveryCodesPayload =
  RegenerateEnterpriseIdentityProviderRecoveryCodesPayload__entity;
export type RegenerateVerifiableDomainTokenInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the verifiable domain to regenerate the verification token of. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RegenerateVerifiableDomainTokenInput'];
};
export type RegenerateVerifiableDomainTokenPayload =
  RegenerateVerifiableDomainTokenPayload__entity;
export type RejectDeploymentsInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Optional comment for rejecting deployments */
  readonly comment: Option<string>;
  /** The ids of environments to reject deployments */
  readonly environmentIds: ReadonlyArray<string>;
  /** The node ID of the workflow run containing the pending deployments. */
  readonly workflowRunId: string;
} & {
  readonly [nominal]: readonly ['RejectDeploymentsInput'];
};
export type RejectDeploymentsPayload = RejectDeploymentsPayload__entity;
export type RejectPendingIssueSuggestionsInput = {
  /** The ID of the actor whose suggestions to reject. */
  readonly actorId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue the suggestions apply to. */
  readonly issueId: string;
  /** The pending suggestions to reject. All are rejected atomically; any failure rolls back the entire batch. */
  readonly suggestions: ReadonlyArray<PendingIssueSuggestionRef>;
} & {
  readonly [nominal]: readonly ['RejectPendingIssueSuggestionsInput'];
};
export type RejectPendingIssueSuggestionsPayload =
  RejectPendingIssueSuggestionsPayload__entity;
export type Release = {
  /** The Node ID of the Release object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Release'];
};
export type ReleaseAsset = {
  /** The Node ID of the ReleaseAsset object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ReleaseAsset'];
};
export type ReleaseAssetConnection = ReleaseAssetConnection__entity;
export type ReleaseAssetEdge = ReleaseAssetEdge__entity;
export type ReleaseConnection = ReleaseConnection__entity;
export type ReleaseEdge = ReleaseEdge__entity;
export type ReleaseOrder = {
  /** The direction in which to order releases by the specified field. */
  readonly direction: OrderDirection;
  /** The field in which to order releases by. */
  readonly field: ReleaseOrderField;
} & {
  readonly [nominal]: readonly ['ReleaseOrder'];
};
export type ReleaseOrderField = {
  readonly kind: 'ReleaseOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'ReleaseOrderField.NAME';
  readonly value: null;
};
export type RemoveAssigneesFromAssignableInput = {
  /** The id of the assignable object to remove assignees from. */
  readonly assignableId: string;
  /** The ids of actors to remove as assignees. */
  readonly assigneeIds: ReadonlyArray<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
} & {
  readonly [nominal]: readonly ['RemoveAssigneesFromAssignableInput'];
};
export type RemoveAssigneesFromAssignablePayload =
  RemoveAssigneesFromAssignablePayload__entity;
export type RemoveBlockedByInput = {
  /** The ID of the blocking issue. */
  readonly blockingIssueId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the blocked issue. */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['RemoveBlockedByInput'];
};
export type RemoveBlockedByPayload = RemoveBlockedByPayload__entity;
export type RemoveCloseIssueReferencesInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the issue to remove closing references from. */
  readonly issueId: string;
  /** IDs of manually linked pull requests to remove. Auto-detected closing references are left unchanged. Limit: 10. */
  readonly pullRequestIds: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['RemoveCloseIssueReferencesInput'];
};
export type RemoveCloseIssueReferencesPayload =
  RemoveCloseIssueReferencesPayload__entity;
export type RemoveEnterpriseAdminInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Enterprise ID from which to remove the administrator. */
  readonly enterpriseId: string;
  /** The login of the user to remove as an administrator. */
  readonly login: string;
} & {
  readonly [nominal]: readonly ['RemoveEnterpriseAdminInput'];
};
export type RemoveEnterpriseAdminPayload = RemoveEnterpriseAdminPayload__entity;
export type RemoveEnterpriseIdentityProviderInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise from which to remove the identity provider. */
  readonly enterpriseId: string;
} & {
  readonly [nominal]: readonly ['RemoveEnterpriseIdentityProviderInput'];
};
export type RemoveEnterpriseIdentityProviderPayload =
  RemoveEnterpriseIdentityProviderPayload__entity;
export type RemoveEnterpriseMemberInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise from which the user should be removed. */
  readonly enterpriseId: string;
  /** The ID of the user to remove from the enterprise. */
  readonly userId: string;
} & {
  readonly [nominal]: readonly ['RemoveEnterpriseMemberInput'];
};
export type RemoveEnterpriseMemberPayload =
  RemoveEnterpriseMemberPayload__entity;
export type RemoveEnterpriseOrganizationInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise from which the organization should be removed. */
  readonly enterpriseId: string;
  /** The ID of the organization to remove from the enterprise. */
  readonly organizationId: string;
} & {
  readonly [nominal]: readonly ['RemoveEnterpriseOrganizationInput'];
};
export type RemoveEnterpriseOrganizationPayload =
  RemoveEnterpriseOrganizationPayload__entity;
export type RemoveEnterpriseSupportEntitlementInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Enterprise which the admin belongs to. */
  readonly enterpriseId: string;
  /** The login of a member who will lose the support entitlement. */
  readonly login: string;
} & {
  readonly [nominal]: readonly ['RemoveEnterpriseSupportEntitlementInput'];
};
export type RemoveEnterpriseSupportEntitlementPayload =
  RemoveEnterpriseSupportEntitlementPayload__entity;
export type RemoveLabelsFromLabelableInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ids of labels to remove. */
  readonly labelIds: ReadonlyArray<string>;
  /** The id of the Labelable to remove labels from. */
  readonly labelableId: string;
} & {
  readonly [nominal]: readonly ['RemoveLabelsFromLabelableInput'];
};
export type RemoveLabelsFromLabelablePayload =
  RemoveLabelsFromLabelablePayload__entity;
export type RemoveOutsideCollaboratorInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the organization to remove the outside collaborator from. */
  readonly organizationId: string;
  /** The ID of the outside collaborator to remove. */
  readonly userId: string;
} & {
  readonly [nominal]: readonly ['RemoveOutsideCollaboratorInput'];
};
export type RemoveOutsideCollaboratorPayload =
  RemoveOutsideCollaboratorPayload__entity;
export type RemovePullRequestCreationCapBypassUsersInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the repository. */
  readonly repositoryId: string;
  /** The Node IDs of the users to remove from the bypass list. */
  readonly userIds: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['RemovePullRequestCreationCapBypassUsersInput'];
};
export type RemovePullRequestCreationCapBypassUsersPayload =
  RemovePullRequestCreationCapBypassUsersPayload__entity;
export type RemoveReactionInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The name of the emoji reaction to remove. */
  readonly content: ReactionContent;
  /** The Node ID of the subject to modify. */
  readonly subjectId: string;
} & {
  readonly [nominal]: readonly ['RemoveReactionInput'];
};
export type RemoveReactionPayload = RemoveReactionPayload__entity;
export type RemoveRelatesToInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue. */
  readonly issueId: string;
  /** The ID of the previously related issue. */
  readonly relatedIssueId: string;
} & {
  readonly [nominal]: readonly ['RemoveRelatesToInput'];
};
export type RemoveRelatesToPayload = RemoveRelatesToPayload__entity;
export type RemoveStarInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Starrable ID to unstar. */
  readonly starrableId: string;
} & {
  readonly [nominal]: readonly ['RemoveStarInput'];
};
export type RemoveStarPayload = RemoveStarPayload__entity;
export type RemoveSubIssueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the issue. */
  readonly issueId: string;
  /** The id of the sub-issue. */
  readonly subIssueId: string;
} & {
  readonly [nominal]: readonly ['RemoveSubIssueInput'];
};
export type RemoveSubIssuePayload = RemoveSubIssuePayload__entity;
export type RemoveUpvoteInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the discussion or comment to remove upvote. */
  readonly subjectId: string;
} & {
  readonly [nominal]: readonly ['RemoveUpvoteInput'];
};
export type RemoveUpvotePayload = RemoveUpvotePayload__entity;
export type RemovedFromMergeQueueEvent = {
  /** The Node ID of the RemovedFromMergeQueueEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RemovedFromMergeQueueEvent'];
};
export type RemovedFromProjectEvent = {
  /** The Node ID of the RemovedFromProjectEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RemovedFromProjectEvent'];
};
export type RemovedFromProjectV2Event = {
  /** The Node ID of the RemovedFromProjectV2Event object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RemovedFromProjectV2Event'];
};
export type RemovedFromStackEvent = {
  /** The Node ID of the RemovedFromStackEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RemovedFromStackEvent'];
};
export type RenamedTitleEvent = {
  /** The Node ID of the RenamedTitleEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RenamedTitleEvent'];
};
export type ReopenDiscussionInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the discussion to be reopened. */
  readonly discussionId: string;
} & {
  readonly [nominal]: readonly ['ReopenDiscussionInput'];
};
export type ReopenDiscussionPayload = ReopenDiscussionPayload__entity;
export type ReopenIssueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the issue to be opened. */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['ReopenIssueInput'];
};
export type ReopenIssuePayload = ReopenIssuePayload__entity;
export type ReopenPullRequestInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the pull request to be reopened. */
  readonly pullRequestId: string;
} & {
  readonly [nominal]: readonly ['ReopenPullRequestInput'];
};
export type ReopenPullRequestPayload = ReopenPullRequestPayload__entity;
export type ReopenedEvent = {
  /** The Node ID of the ReopenedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ReopenedEvent'];
};
export type ReorderEnvironmentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the environment to modify */
  readonly environmentId: string;
  /** The desired position of the environment */
  readonly position: number;
} & {
  readonly [nominal]: readonly ['ReorderEnvironmentInput'];
};
export type ReorderEnvironmentPayload = ReorderEnvironmentPayload__entity;
export type ReplaceActorsForAssignableInput = {
  /**
   * The ids of the actors to replace the existing assignees. May be used as an
   * alternative to or in conjunction with actorLogins.
   */
  readonly actorIds: Type1__Option;
  /**
   * The usernames of the actors to replace the existing assignees. May be used as
   * an alternative to or in conjunction with actorIds. For bots, use the login
   * format with [bot] suffix (e.g., 'my-app[bot]').
   */
  readonly actorLogins: Type1__Option;
  /** Configuration for assigning an AI agent to this issue. */
  readonly agentAssignment: Option<AgentAssignmentInput>;
  /** The id of the assignable object to replace the assignees for. */
  readonly assignableId: string;
  /**
   * An array of actors to set as assignees, each with optional rationale or
   * suggest flag. Mutually exclusive with `actorIds` and `actorLogins`.
   */
  readonly assignees: Type2__AssigneeUpdateInput;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
} & {
  readonly [nominal]: readonly ['ReplaceActorsForAssignableInput'];
};
export type ReplaceActorsForAssignablePayload =
  ReplaceActorsForAssignablePayload__entity;
export type RepoAccessAuditEntry = {
  /** The Node ID of the RepoAccessAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoAccessAuditEntry'];
};
export type RepoAccessAuditEntryVisibility = {
  readonly kind: 'RepoAccessAuditEntryVisibility.INTERNAL';
  readonly value: null;
} | {
  readonly kind: 'RepoAccessAuditEntryVisibility.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'RepoAccessAuditEntryVisibility.PUBLIC';
  readonly value: null;
};
export type RepoAddMemberAuditEntry = {
  /** The Node ID of the RepoAddMemberAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoAddMemberAuditEntry'];
};
export type RepoAddMemberAuditEntryVisibility = {
  readonly kind: 'RepoAddMemberAuditEntryVisibility.INTERNAL';
  readonly value: null;
} | {
  readonly kind: 'RepoAddMemberAuditEntryVisibility.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'RepoAddMemberAuditEntryVisibility.PUBLIC';
  readonly value: null;
};
export type RepoAddTopicAuditEntry = {
  /** The Node ID of the RepoAddTopicAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoAddTopicAuditEntry'];
};
export type RepoArchivedAuditEntry = {
  /** The Node ID of the RepoArchivedAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoArchivedAuditEntry'];
};
export type RepoArchivedAuditEntryVisibility = {
  readonly kind: 'RepoArchivedAuditEntryVisibility.INTERNAL';
  readonly value: null;
} | {
  readonly kind: 'RepoArchivedAuditEntryVisibility.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'RepoArchivedAuditEntryVisibility.PUBLIC';
  readonly value: null;
};
export type RepoChangeMergeSettingAuditEntry = {
  /** The Node ID of the RepoChangeMergeSettingAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoChangeMergeSettingAuditEntry'];
};
export type RepoChangeMergeSettingAuditEntryMergeType = {
  readonly kind: 'RepoChangeMergeSettingAuditEntryMergeType.MERGE';
  readonly value: null;
} | {
  readonly kind: 'RepoChangeMergeSettingAuditEntryMergeType.REBASE';
  readonly value: null;
} | {
  readonly kind: 'RepoChangeMergeSettingAuditEntryMergeType.SQUASH';
  readonly value: null;
};
export type RepoConfigDisableAnonymousGitAccessAuditEntry = {
  /** The Node ID of the RepoConfigDisableAnonymousGitAccessAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly [
    'RepoConfigDisableAnonymousGitAccessAuditEntry',
  ];
};
export type RepoConfigDisableCollaboratorsOnlyAuditEntry = {
  /** The Node ID of the RepoConfigDisableCollaboratorsOnlyAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoConfigDisableCollaboratorsOnlyAuditEntry'];
};
export type RepoConfigDisableContributorsOnlyAuditEntry = {
  /** The Node ID of the RepoConfigDisableContributorsOnlyAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoConfigDisableContributorsOnlyAuditEntry'];
};
export type RepoConfigDisableSockpuppetDisallowedAuditEntry = {
  /** The Node ID of the RepoConfigDisableSockpuppetDisallowedAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly [
    'RepoConfigDisableSockpuppetDisallowedAuditEntry',
  ];
};
export type RepoConfigEnableAnonymousGitAccessAuditEntry = {
  /** The Node ID of the RepoConfigEnableAnonymousGitAccessAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoConfigEnableAnonymousGitAccessAuditEntry'];
};
export type RepoConfigEnableCollaboratorsOnlyAuditEntry = {
  /** The Node ID of the RepoConfigEnableCollaboratorsOnlyAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoConfigEnableCollaboratorsOnlyAuditEntry'];
};
export type RepoConfigEnableContributorsOnlyAuditEntry = {
  /** The Node ID of the RepoConfigEnableContributorsOnlyAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoConfigEnableContributorsOnlyAuditEntry'];
};
export type RepoConfigEnableSockpuppetDisallowedAuditEntry = {
  /** The Node ID of the RepoConfigEnableSockpuppetDisallowedAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly [
    'RepoConfigEnableSockpuppetDisallowedAuditEntry',
  ];
};
export type RepoConfigLockAnonymousGitAccessAuditEntry = {
  /** The Node ID of the RepoConfigLockAnonymousGitAccessAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoConfigLockAnonymousGitAccessAuditEntry'];
};
export type RepoConfigUnlockAnonymousGitAccessAuditEntry = {
  /** The Node ID of the RepoConfigUnlockAnonymousGitAccessAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoConfigUnlockAnonymousGitAccessAuditEntry'];
};
export type RepoCreateAuditEntry = {
  /** The Node ID of the RepoCreateAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoCreateAuditEntry'];
};
export type RepoCreateAuditEntryVisibility = {
  readonly kind: 'RepoCreateAuditEntryVisibility.INTERNAL';
  readonly value: null;
} | {
  readonly kind: 'RepoCreateAuditEntryVisibility.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'RepoCreateAuditEntryVisibility.PUBLIC';
  readonly value: null;
};
export type RepoDestroyAuditEntry = {
  /** The Node ID of the RepoDestroyAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoDestroyAuditEntry'];
};
export type RepoDestroyAuditEntryVisibility = {
  readonly kind: 'RepoDestroyAuditEntryVisibility.INTERNAL';
  readonly value: null;
} | {
  readonly kind: 'RepoDestroyAuditEntryVisibility.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'RepoDestroyAuditEntryVisibility.PUBLIC';
  readonly value: null;
};
export type RepoRemoveMemberAuditEntry = {
  /** The Node ID of the RepoRemoveMemberAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoRemoveMemberAuditEntry'];
};
export type RepoRemoveMemberAuditEntryVisibility = {
  readonly kind: 'RepoRemoveMemberAuditEntryVisibility.INTERNAL';
  readonly value: null;
} | {
  readonly kind: 'RepoRemoveMemberAuditEntryVisibility.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'RepoRemoveMemberAuditEntryVisibility.PUBLIC';
  readonly value: null;
};
export type RepoRemoveTopicAuditEntry = {
  /** The Node ID of the RepoRemoveTopicAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepoRemoveTopicAuditEntry'];
};
export type ReportedContentClassifiers = {
  readonly kind: 'ReportedContentClassifiers.ABUSE';
  readonly value: null;
} | {
  readonly kind: 'ReportedContentClassifiers.DUPLICATE';
  readonly value: null;
} | {
  readonly kind: 'ReportedContentClassifiers.LOW_QUALITY';
  readonly value: null;
} | {
  readonly kind: 'ReportedContentClassifiers.OFF_TOPIC';
  readonly value: null;
} | {
  readonly kind: 'ReportedContentClassifiers.OUTDATED';
  readonly value: null;
} | {
  readonly kind: 'ReportedContentClassifiers.RESOLVED';
  readonly value: null;
} | {
  readonly kind: 'ReportedContentClassifiers.SPAM';
  readonly value: null;
};
export type Repository = {
  /** The Node ID of the Repository object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Repository'];
};
export type RepositoryAffiliation = {
  readonly kind: 'RepositoryAffiliation.COLLABORATOR';
  readonly value: null;
} | {
  readonly kind: 'RepositoryAffiliation.ORGANIZATION_MEMBER';
  readonly value: null;
} | {
  readonly kind: 'RepositoryAffiliation.OWNER';
  readonly value: null;
};
export type RepositoryCodeowners = RepositoryCodeowners__entity;
export type RepositoryCodeownersError = RepositoryCodeownersError__entity;
export type RepositoryCollaboratorConnection =
  RepositoryCollaboratorConnection__entity;
export type RepositoryCollaboratorEdge = RepositoryCollaboratorEdge__entity;
export type RepositoryConnection = RepositoryConnection__entity;
export type RepositoryContactLink = RepositoryContactLink__entity;
export type RepositoryContributionType = {
  readonly kind: 'RepositoryContributionType.COMMIT';
  readonly value: null;
} | {
  readonly kind: 'RepositoryContributionType.ISSUE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryContributionType.PULL_REQUEST';
  readonly value: null;
} | {
  readonly kind: 'RepositoryContributionType.PULL_REQUEST_REVIEW';
  readonly value: null;
} | {
  readonly kind: 'RepositoryContributionType.REPOSITORY';
  readonly value: null;
};
export type RepositoryCopilotCodeReviewEffort =
  RepositoryCopilotCodeReviewEffort__entity;
export type RepositoryCopilotCodeReviewEffortSetting = {
  readonly kind: 'RepositoryCopilotCodeReviewEffortSetting.ADAPTIVE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryCopilotCodeReviewEffortSetting.BALANCED';
  readonly value: null;
} | {
  readonly kind: 'RepositoryCopilotCodeReviewEffortSetting.INHERIT';
  readonly value: null;
} | {
  readonly kind: 'RepositoryCopilotCodeReviewEffortSetting.LITE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryCopilotCodeReviewEffortSetting.MAX';
  readonly value: null;
};
export type RepositoryCopilotCodeReviewSettings =
  RepositoryCopilotCodeReviewSettings__entity;
export type RepositoryCustomProperty = {
  /** The Node ID of the RepositoryCustomProperty object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryCustomProperty'];
};
export type RepositoryCustomPropertyConnection =
  RepositoryCustomPropertyConnection__entity;
export type RepositoryCustomPropertyEdge = RepositoryCustomPropertyEdge__entity;
export type RepositoryCustomPropertyValue =
  RepositoryCustomPropertyValue__entity;
export type RepositoryCustomPropertyValueConnection =
  RepositoryCustomPropertyValueConnection__entity;
export type RepositoryCustomPropertyValueEdge =
  RepositoryCustomPropertyValueEdge__entity;
export type RepositoryCustomPropertyValuesEditableBy = {
  readonly kind: 'RepositoryCustomPropertyValuesEditableBy.ORG_ACTORS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryCustomPropertyValuesEditableBy.ORG_AND_REPO_ACTORS';
  readonly value: null;
};
export type RepositoryEdge = RepositoryEdge__entity;
export type RepositoryIdConditionTarget = RepositoryIdConditionTarget__entity;
export type RepositoryIdConditionTargetInput = {
  /** One of these repo IDs must match the repo. */
  readonly repositoryIds: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['RepositoryIdConditionTargetInput'];
};
export type RepositoryInteractionAbility = RepositoryInteractionAbility__entity;
export type RepositoryInteractionLimit = {
  readonly kind: 'RepositoryInteractionLimit.COLLABORATORS_ONLY';
  readonly value: null;
} | {
  readonly kind: 'RepositoryInteractionLimit.CONTRIBUTORS_ONLY';
  readonly value: null;
} | {
  readonly kind: 'RepositoryInteractionLimit.EXISTING_USERS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryInteractionLimit.NO_LIMIT';
  readonly value: null;
};
export type RepositoryInteractionLimitExpiry = {
  readonly kind: 'RepositoryInteractionLimitExpiry.ONE_DAY';
  readonly value: null;
} | {
  readonly kind: 'RepositoryInteractionLimitExpiry.ONE_MONTH';
  readonly value: null;
} | {
  readonly kind: 'RepositoryInteractionLimitExpiry.ONE_WEEK';
  readonly value: null;
} | {
  readonly kind: 'RepositoryInteractionLimitExpiry.SIX_MONTHS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryInteractionLimitExpiry.THREE_DAYS';
  readonly value: null;
};
export type RepositoryInteractionLimitOrigin = {
  readonly kind: 'RepositoryInteractionLimitOrigin.ORGANIZATION';
  readonly value: null;
} | {
  readonly kind: 'RepositoryInteractionLimitOrigin.REPOSITORY';
  readonly value: null;
} | {
  readonly kind: 'RepositoryInteractionLimitOrigin.USER';
  readonly value: null;
};
export type RepositoryInvitation = {
  /** The Node ID of the RepositoryInvitation object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryInvitation'];
};
export type RepositoryInvitationConnection =
  RepositoryInvitationConnection__entity;
export type RepositoryInvitationEdge = RepositoryInvitationEdge__entity;
export type RepositoryInvitationOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order repository invitations by. */
  readonly field: RepositoryInvitationOrderField;
} & {
  readonly [nominal]: readonly ['RepositoryInvitationOrder'];
};
export type RepositoryInvitationOrderField = {
  readonly kind: 'RepositoryInvitationOrderField.CREATED_AT';
  readonly value: null;
};
export type RepositoryLockReason = {
  readonly kind: 'RepositoryLockReason.BILLING';
  readonly value: null;
} | {
  readonly kind: 'RepositoryLockReason.MIGRATING';
  readonly value: null;
} | {
  readonly kind: 'RepositoryLockReason.MOVING';
  readonly value: null;
} | {
  readonly kind: 'RepositoryLockReason.RENAME';
  readonly value: null;
} | {
  readonly kind: 'RepositoryLockReason.TRADE_RESTRICTION';
  readonly value: null;
} | {
  readonly kind: 'RepositoryLockReason.TRANSFERRING_OWNERSHIP';
  readonly value: null;
};
export type RepositoryMigration = {
  /** The Node ID of the RepositoryMigration object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryMigration'];
};
export type RepositoryMigrationConnection =
  RepositoryMigrationConnection__entity;
export type RepositoryMigrationEdge = RepositoryMigrationEdge__entity;
export type RepositoryMigrationOrder = {
  /** The ordering direction. */
  readonly direction: RepositoryMigrationOrderDirection;
  /** The field to order repository migrations by. */
  readonly field: RepositoryMigrationOrderField;
} & {
  readonly [nominal]: readonly ['RepositoryMigrationOrder'];
};
export type RepositoryMigrationOrderDirection = {
  readonly kind: 'RepositoryMigrationOrderDirection.ASC';
  readonly value: null;
} | {
  readonly kind: 'RepositoryMigrationOrderDirection.DESC';
  readonly value: null;
};
export type RepositoryMigrationOrderField = {
  readonly kind: 'RepositoryMigrationOrderField.CREATED_AT';
  readonly value: null;
};
export type RepositoryNameConditionTarget =
  RepositoryNameConditionTarget__entity;
export type RepositoryNameConditionTargetInput = {
  /** Array of repository names or patterns to exclude. The condition will not pass if any of these patterns match. */
  readonly exclude: ReadonlyArray<string>;
  /**
   * Array of repository names or patterns to include. One of these patterns must
   * match for the condition to pass. Also accepts `~ALL` to include all repositories.
   */
  readonly include: ReadonlyArray<string>;
  /** Target changes that match these patterns will be prevented except by those with bypass permissions. */
  readonly protected: Option<boolean>;
} & {
  readonly [nominal]: readonly ['RepositoryNameConditionTargetInput'];
};
export type RepositoryOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order repositories by. */
  readonly field: RepositoryOrderField;
} & {
  readonly [nominal]: readonly ['RepositoryOrder'];
};
export type RepositoryOrderField = {
  readonly kind: 'RepositoryOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'RepositoryOrderField.NAME';
  readonly value: null;
} | {
  readonly kind: 'RepositoryOrderField.PUSHED_AT';
  readonly value: null;
} | {
  readonly kind: 'RepositoryOrderField.STARGAZERS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryOrderField.UPDATED_AT';
  readonly value: null;
};
export type RepositoryPermission = {
  readonly kind: 'RepositoryPermission.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'RepositoryPermission.MAINTAIN';
  readonly value: null;
} | {
  readonly kind: 'RepositoryPermission.MODERATE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryPermission.READ';
  readonly value: null;
} | {
  readonly kind: 'RepositoryPermission.TRIAGE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryPermission.TRIAGE_PLUS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryPermission.WRITE';
  readonly value: null;
};
export type RepositoryPlanFeatures = RepositoryPlanFeatures__entity;
export type RepositoryPrivacy = {
  readonly kind: 'RepositoryPrivacy.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryPrivacy.PUBLIC';
  readonly value: null;
};
export type RepositoryPropertyConditionTarget =
  RepositoryPropertyConditionTarget__entity;
export type RepositoryPropertyConditionTargetInput = {
  /** Array of repository properties that must not match. */
  readonly exclude: ReadonlyArray<PropertyTargetDefinitionInput>;
  /** Array of repository properties that must match */
  readonly include: ReadonlyArray<PropertyTargetDefinitionInput>;
} & {
  readonly [nominal]: readonly ['RepositoryPropertyConditionTargetInput'];
};
export type RepositoryRule = {
  /** The Node ID of the RepositoryRule object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryRule'];
};
export type RepositoryRuleConditions = RepositoryRuleConditions__entity;
export type RepositoryRuleConditionsInput = {
  /** Configuration for the organization_property condition */
  readonly organizationProperty: Option<
    OrganizationPropertyConditionTargetInput
  >;
  /** Configuration for the ref_name condition */
  readonly refName: Option<RefNameConditionTargetInput>;
  /** Configuration for the repository_id condition */
  readonly repositoryId: Option<RepositoryIdConditionTargetInput>;
  /** Configuration for the repository_name condition */
  readonly repositoryName: Option<RepositoryNameConditionTargetInput>;
  /** Configuration for the repository_property condition */
  readonly repositoryProperty: Option<RepositoryPropertyConditionTargetInput>;
} & {
  readonly [nominal]: readonly ['RepositoryRuleConditionsInput'];
};
export type RepositoryRuleConnection = RepositoryRuleConnection__entity;
export type RepositoryRuleEdge = RepositoryRuleEdge__entity;
export type RepositoryRuleInput = {
  /** Optional ID of this rule when updating */
  readonly id: Option<string>;
  /** The parameters for the rule. */
  readonly parameters: Option<RuleParametersInput>;
  /** The type of rule to create. */
  readonly type: RepositoryRuleType;
} & {
  readonly [nominal]: readonly ['RepositoryRuleInput'];
};
export type RepositoryRuleOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order repository rules by. */
  readonly field: RepositoryRuleOrderField;
} & {
  readonly [nominal]: readonly ['RepositoryRuleOrder'];
};
export type RepositoryRuleOrderField = {
  readonly kind: 'RepositoryRuleOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleOrderField.TYPE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleOrderField.UPDATED_AT';
  readonly value: null;
};
export type RepositoryRuleType = {
  readonly kind: 'RepositoryRuleType.AUTHORIZATION';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.BRANCH_NAME_PATTERN';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.CODE_COVERAGE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.CODE_QUALITY';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.CODE_SCANNING';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.COMMITTER_EMAIL_PATTERN';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.COMMIT_AUTHOR_EMAIL_PATTERN';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.COMMIT_MESSAGE_PATTERN';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.COPILOT_CODE_REVIEW';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.CREATION';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.DELETION';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.FILE_EXTENSION_RESTRICTION';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.FILE_PATH_RESTRICTION';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.LICENSE_COMPLIANCE_SCANNING';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.LOCK_BRANCH';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.MAX_FILE_PATH_LENGTH';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.MAX_FILE_SIZE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.MAX_REF_UPDATES';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.MERGE_QUEUE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.MERGE_QUEUE_LOCKED_REF';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.NON_FAST_FORWARD';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.PULL_REQUEST';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.REQUIRED_DEPLOYMENTS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.REQUIRED_LINEAR_HISTORY';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.REQUIRED_REVIEW_THREAD_RESOLUTION';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.REQUIRED_SIGNATURES';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.REQUIRED_STATUS_CHECKS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.REQUIRED_WORKFLOW_STATUS_CHECKS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.SECRET_SCANNING';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.TAG';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.TAG_NAME_PATTERN';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.UNKNOWN';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.UPDATE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.WORKFLOWS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRuleType.WORKFLOW_UPDATES';
  readonly value: null;
};
export type RepositoryRuleset = {
  /** The Node ID of the RepositoryRuleset object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryRuleset'];
};
export type RepositoryRulesetBypassActor = {
  /** The Node ID of the RepositoryRulesetBypassActor object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryRulesetBypassActor'];
};
export type RepositoryRulesetBypassActorBypassMode = {
  readonly kind: 'RepositoryRulesetBypassActorBypassMode.ALWAYS';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRulesetBypassActorBypassMode.EXEMPT';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRulesetBypassActorBypassMode.PULL_REQUEST';
  readonly value: null;
};
export type RepositoryRulesetBypassActorConnection =
  RepositoryRulesetBypassActorConnection__entity;
export type RepositoryRulesetBypassActorEdge =
  RepositoryRulesetBypassActorEdge__entity;
export type RepositoryRulesetConnection = RepositoryRulesetConnection__entity;
export type RepositoryRulesetEdge = RepositoryRulesetEdge__entity;
export type RepositoryRulesetTarget = {
  readonly kind: 'RepositoryRulesetTarget.BRANCH';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRulesetTarget.PUSH';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRulesetTarget.REPOSITORY';
  readonly value: null;
} | {
  readonly kind: 'RepositoryRulesetTarget.TAG';
  readonly value: null;
};
export type RepositorySuggestedActorFilter = {
  readonly kind: 'RepositorySuggestedActorFilter.CAN_BE_ASSIGNED';
  readonly value: null;
} | {
  readonly kind: 'RepositorySuggestedActorFilter.CAN_BE_AUTHOR';
  readonly value: null;
};
export type RepositoryTopic = {
  /** The Node ID of the RepositoryTopic object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryTopic'];
};
export type RepositoryTopicConnection = RepositoryTopicConnection__entity;
export type RepositoryTopicEdge = RepositoryTopicEdge__entity;
export type RepositoryVisibility = {
  readonly kind: 'RepositoryVisibility.INTERNAL';
  readonly value: null;
} | {
  readonly kind: 'RepositoryVisibility.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryVisibility.PUBLIC';
  readonly value: null;
};
export type RepositoryVisibilityChangeDisableAuditEntry = {
  /** The Node ID of the RepositoryVisibilityChangeDisableAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryVisibilityChangeDisableAuditEntry'];
};
export type RepositoryVisibilityChangeEnableAuditEntry = {
  /** The Node ID of the RepositoryVisibilityChangeEnableAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryVisibilityChangeEnableAuditEntry'];
};
export type RepositoryVulnerabilityAlert = {
  /** The Node ID of the RepositoryVulnerabilityAlert object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['RepositoryVulnerabilityAlert'];
};
export type RepositoryVulnerabilityAlertConnection =
  RepositoryVulnerabilityAlertConnection__entity;
export type RepositoryVulnerabilityAlertDependencyRelationship = {
  readonly kind: 'RepositoryVulnerabilityAlertDependencyRelationship.DIRECT';
  readonly value: null;
} | {
  readonly kind:
    'RepositoryVulnerabilityAlertDependencyRelationship.INCONCLUSIVE';
  readonly value: null;
} | {
  readonly kind:
    'RepositoryVulnerabilityAlertDependencyRelationship.TRANSITIVE';
  readonly value: null;
} | {
  readonly kind: 'RepositoryVulnerabilityAlertDependencyRelationship.UNKNOWN';
  readonly value: null;
};
export type RepositoryVulnerabilityAlertDependencyScope = {
  readonly kind: 'RepositoryVulnerabilityAlertDependencyScope.DEVELOPMENT';
  readonly value: null;
} | {
  readonly kind: 'RepositoryVulnerabilityAlertDependencyScope.RUNTIME';
  readonly value: null;
};
export type RepositoryVulnerabilityAlertEdge =
  RepositoryVulnerabilityAlertEdge__entity;
export type RepositoryVulnerabilityAlertState = {
  readonly kind: 'RepositoryVulnerabilityAlertState.AUTO_DISMISSED';
  readonly value: null;
} | {
  readonly kind: 'RepositoryVulnerabilityAlertState.DISMISSED';
  readonly value: null;
} | {
  readonly kind: 'RepositoryVulnerabilityAlertState.FIXED';
  readonly value: null;
} | {
  readonly kind: 'RepositoryVulnerabilityAlertState.OPEN';
  readonly value: null;
};
export type ReprioritizeSubIssueInput = {
  /** The id of the sub-issue to be prioritized after (either positional argument after OR before should be specified). */
  readonly afterId: Option<string>;
  /** The id of the sub-issue to be prioritized before (either positional argument after OR before should be specified). */
  readonly beforeId: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The id of the parent issue. */
  readonly issueId: string;
  /** The id of the sub-issue to reprioritize. */
  readonly subIssueId: string;
} & {
  readonly [nominal]: readonly ['ReprioritizeSubIssueInput'];
};
export type ReprioritizeSubIssuePayload = ReprioritizeSubIssuePayload__entity;
export type RequestCopilotCodeReviewInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pull request to modify. */
  readonly pullRequestId: string;
  /** The effort level to use for the Copilot code review. Omit to use the default effort level. */
  readonly reviewEffort: Option<CopilotCodeReviewEffort>;
} & {
  readonly [nominal]: readonly ['RequestCopilotCodeReviewInput'];
};
export type RequestCopilotCodeReviewPayload =
  RequestCopilotCodeReviewPayload__entity;
export type RequestReviewsByLoginInput = {
  /** The logins of the bots to request reviews from, including the [bot] suffix (e.g., 'copilot-pull-request-reviewer[bot]'). */
  readonly botLogins: Type1__Option;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pull request to modify. */
  readonly pullRequestId: string;
  /** The slugs of the teams to request reviews from (format: 'org/team-slug'). */
  readonly teamSlugs: Type1__Option;
  /** Add users to the set rather than replace. */
  readonly union: Option<boolean>;
  /** The login strings of the users to request reviews from. */
  readonly userLogins: Type1__Option;
} & {
  readonly [nominal]: readonly ['RequestReviewsByLoginInput'];
};
export type RequestReviewsByLoginPayload = RequestReviewsByLoginPayload__entity;
export type RequestReviewsInput = {
  /** The Node IDs of the bot to request. */
  readonly botIds: Type1__Option;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pull request to modify. */
  readonly pullRequestId: string;
  /** The Node IDs of the team to request. */
  readonly teamIds: Type1__Option;
  /** Add users to the set rather than replace. */
  readonly union: Option<boolean>;
  /** The Node IDs of the user to request. */
  readonly userIds: Type1__Option;
} & {
  readonly [nominal]: readonly ['RequestReviewsInput'];
};
export type RequestReviewsPayload = RequestReviewsPayload__entity;
export type RequestableCheckStatusState = {
  readonly kind: 'RequestableCheckStatusState.COMPLETED';
  readonly value: null;
} | {
  readonly kind: 'RequestableCheckStatusState.IN_PROGRESS';
  readonly value: null;
} | {
  readonly kind: 'RequestableCheckStatusState.PENDING';
  readonly value: null;
} | {
  readonly kind: 'RequestableCheckStatusState.QUEUED';
  readonly value: null;
} | {
  readonly kind: 'RequestableCheckStatusState.WAITING';
  readonly value: null;
};
export type RequestedReviewerConnection = RequestedReviewerConnection__entity;
export type RequestedReviewerEdge = RequestedReviewerEdge__entity;
export type RequiredDeploymentsParameters =
  RequiredDeploymentsParameters__entity;
export type RequiredDeploymentsParametersInput = {
  /** The environments that must be successfully deployed to before branches can be merged. */
  readonly requiredDeploymentEnvironments: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['RequiredDeploymentsParametersInput'];
};
export type RequiredReviewerConfiguration =
  RequiredReviewerConfiguration__entity;
export type RequiredReviewerConfigurationInput = {
  /**
   * Array of file patterns. Pull requests which change matching files must be
   * approved by the specified team. File patterns use fnmatch syntax.
   */
  readonly filePatterns: ReadonlyArray<string>;
  /**
   * Minimum number of approvals required from the specified team. If set to zero,
   * the team will be added to the pull request but approval is optional.
   */
  readonly minimumApprovals: number;
  /** Node ID of the team which must review changes to matching files. */
  readonly reviewerId: string;
} & {
  readonly [nominal]: readonly ['RequiredReviewerConfigurationInput'];
};
export type RequiredStatusCheckDescription =
  RequiredStatusCheckDescription__entity;
export type RequiredStatusCheckInput = {
  /**
   * The ID of the App that must set the status in order for it to be accepted.
   * Omit this value to use whichever app has recently been setting this status, or
   * use "any" to allow any app to set the status.
   */
  readonly appId: Option<string>;
  /** Status check context that must pass for commits to be accepted to the matching branch. */
  readonly context: string;
} & {
  readonly [nominal]: readonly ['RequiredStatusCheckInput'];
};
export type RequiredStatusChecksParameters =
  RequiredStatusChecksParameters__entity;
export type RequiredStatusChecksParametersInput = {
  /** Allow repositories and branches to be created if a check would otherwise prohibit it. */
  readonly doNotEnforceOnCreate: Option<boolean>;
  /** Status checks that are required. */
  readonly requiredStatusChecks: ReadonlyArray<StatusCheckConfigurationInput>;
  /**
   * Whether pull requests targeting a matching branch must be tested with the
   * latest code. This setting will not take effect unless at least one status
   * check is enabled.
   */
  readonly strictRequiredStatusChecksPolicy: boolean;
} & {
  readonly [nominal]: readonly ['RequiredStatusChecksParametersInput'];
};
export type RerequestCheckSuiteInput = {
  /** The Node ID of the check suite. */
  readonly checkSuiteId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the repository. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['RerequestCheckSuiteInput'];
};
export type RerequestCheckSuitePayload = RerequestCheckSuitePayload__entity;
export type RerequestReviewsInput = {
  /** The Node IDs of the bots to rerequest. */
  readonly botIds: Type1__Option;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pull request to modify. */
  readonly pullRequestId: string;
  /** The Node IDs of the teams to rerequest. */
  readonly teamIds: Type1__Option;
  /** The Node IDs of the users to rerequest. */
  readonly userIds: Type1__Option;
} & {
  readonly [nominal]: readonly ['RerequestReviewsInput'];
};
export type RerequestReviewsPayload = RerequestReviewsPayload__entity;
export type ResolveReviewThreadInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The reason a Copilot code review thread was resolved. */
  readonly resolutionReason: Option<PullRequestReviewThreadResolutionReason>;
  /** The ID of the thread to resolve */
  readonly threadId: string;
} & {
  readonly [nominal]: readonly ['ResolveReviewThreadInput'];
};
export type ResolveReviewThreadPayload = ResolveReviewThreadPayload__entity;
export type RestrictedContribution = RestrictedContribution__entity;
export type Result<$2$T> =
  & ({
    readonly kind: 'Result.Err';
    readonly value: null;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: $2$T;
  })
  & {
    readonly [nominal]: readonly ['Result', (value: $2$T) => $2$T];
  };
export type RetireSponsorsTierInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the published tier to retire. */
  readonly tierId: string;
} & {
  readonly [nominal]: readonly ['RetireSponsorsTierInput'];
};
export type RetireSponsorsTierPayload = RetireSponsorsTierPayload__entity;
export type RevertPullRequestInput = {
  /** The description of the revert pull request. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Indicates whether the revert pull request should be a draft. */
  readonly draft: Option<boolean>;
  /** The ID of the pull request to revert. */
  readonly pullRequestId: string;
  /** The title of the revert pull request. */
  readonly title: Option<string>;
} & {
  readonly [nominal]: readonly ['RevertPullRequestInput'];
};
export type RevertPullRequestPayload = RevertPullRequestPayload__entity;
export type ReviewDismissalAllowance = {
  /** The Node ID of the ReviewDismissalAllowance object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ReviewDismissalAllowance'];
};
export type ReviewDismissalAllowanceConnection =
  ReviewDismissalAllowanceConnection__entity;
export type ReviewDismissalAllowanceEdge = ReviewDismissalAllowanceEdge__entity;
export type ReviewDismissedEvent = {
  /** The Node ID of the ReviewDismissedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ReviewDismissedEvent'];
};
export type ReviewRequest = {
  /** The Node ID of the ReviewRequest object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ReviewRequest'];
};
export type ReviewRequestConnection = ReviewRequestConnection__entity;
export type ReviewRequestEdge = ReviewRequestEdge__entity;
export type ReviewRequestRemovedEvent = {
  /** The Node ID of the ReviewRequestRemovedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ReviewRequestRemovedEvent'];
};
export type ReviewRequestedEvent = {
  /** The Node ID of the ReviewRequestedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['ReviewRequestedEvent'];
};
export type ReviewStatusHovercardContext = ReviewStatusHovercardContext__entity;
export type RevokeEnterpriseOrganizationsMigratorRoleInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise to which all organizations managed by it will be granted the migrator role. */
  readonly enterpriseId: string;
  /** The login of the user to revoke the migrator role */
  readonly login: string;
} & {
  readonly [nominal]: readonly [
    'RevokeEnterpriseOrganizationsMigratorRoleInput',
  ];
};
export type RevokeEnterpriseOrganizationsMigratorRolePayload =
  RevokeEnterpriseOrganizationsMigratorRolePayload__entity;
export type RevokeMigratorRoleInput = {
  /** The user login or Team slug to revoke the migrator role from. */
  readonly actor: string;
  /** Specifies the type of the actor, can be either USER or TEAM. */
  readonly actorType: ActorType;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the organization that the user/team belongs to. */
  readonly organizationId: string;
} & {
  readonly [nominal]: readonly ['RevokeMigratorRoleInput'];
};
export type RevokeMigratorRolePayload = RevokeMigratorRolePayload__entity;
export type RoleInOrganization = {
  readonly kind: 'RoleInOrganization.DIRECT_MEMBER';
  readonly value: null;
} | {
  readonly kind: 'RoleInOrganization.OWNER';
  readonly value: null;
} | {
  readonly kind: 'RoleInOrganization.UNAFFILIATED';
  readonly value: null;
};
export type RuleEnforcement = {
  readonly kind: 'RuleEnforcement.ACTIVE';
  readonly value: null;
} | {
  readonly kind: 'RuleEnforcement.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'RuleEnforcement.EVALUATE';
  readonly value: null;
};
export type RuleParametersInput = {
  /** Parameters used for the `branch_name_pattern` rule type */
  readonly branchNamePattern: Option<BranchNamePatternParametersInput>;
  /** Parameters used for the `code_coverage` rule type */
  readonly codeCoverage: Option<CodeCoverageParametersInput>;
  /** Parameters used for the `code_quality` rule type */
  readonly codeQuality: Option<CodeQualityParametersInput>;
  /** Parameters used for the `code_scanning` rule type */
  readonly codeScanning: Option<CodeScanningParametersInput>;
  /** Parameters used for the `commit_author_email_pattern` rule type */
  readonly commitAuthorEmailPattern: Option<
    CommitAuthorEmailPatternParametersInput
  >;
  /** Parameters used for the `commit_message_pattern` rule type */
  readonly commitMessagePattern: Option<CommitMessagePatternParametersInput>;
  /** Parameters used for the `committer_email_pattern` rule type */
  readonly committerEmailPattern: Option<CommitterEmailPatternParametersInput>;
  /** Parameters used for the `copilot_code_review` rule type */
  readonly copilotCodeReview: Option<CopilotCodeReviewParametersInput>;
  /** Parameters used for the `file_extension_restriction` rule type */
  readonly fileExtensionRestriction: Option<
    FileExtensionRestrictionParametersInput
  >;
  /** Parameters used for the `file_path_restriction` rule type */
  readonly filePathRestriction: Option<FilePathRestrictionParametersInput>;
  /** Parameters used for the `max_file_path_length` rule type */
  readonly maxFilePathLength: Option<MaxFilePathLengthParametersInput>;
  /** Parameters used for the `max_file_size` rule type */
  readonly maxFileSize: Option<MaxFileSizeParametersInput>;
  /** Parameters used for the `merge_queue` rule type */
  readonly mergeQueue: Option<MergeQueueParametersInput>;
  /** Parameters used for the `pull_request` rule type */
  readonly pullRequest: Option<PullRequestParametersInput>;
  /** Parameters used for the `required_deployments` rule type */
  readonly requiredDeployments: Option<RequiredDeploymentsParametersInput>;
  /** Parameters used for the `required_status_checks` rule type */
  readonly requiredStatusChecks: Option<RequiredStatusChecksParametersInput>;
  /** Parameters used for the `tag_name_pattern` rule type */
  readonly tagNamePattern: Option<TagNamePatternParametersInput>;
  /** Parameters used for the `update` rule type */
  readonly update: Option<UpdateParametersInput>;
  /** Parameters used for the `workflows` rule type */
  readonly workflows: Option<WorkflowsParametersInput>;
} & {
  readonly [nominal]: readonly ['RuleParametersInput'];
};
export type SamlDigestAlgorithm = {
  readonly kind: 'SamlDigestAlgorithm.SHA1';
  readonly value: null;
} | {
  readonly kind: 'SamlDigestAlgorithm.SHA256';
  readonly value: null;
} | {
  readonly kind: 'SamlDigestAlgorithm.SHA384';
  readonly value: null;
} | {
  readonly kind: 'SamlDigestAlgorithm.SHA512';
  readonly value: null;
};
export type SamlSignatureAlgorithm = {
  readonly kind: 'SamlSignatureAlgorithm.RSA_SHA1';
  readonly value: null;
} | {
  readonly kind: 'SamlSignatureAlgorithm.RSA_SHA256';
  readonly value: null;
} | {
  readonly kind: 'SamlSignatureAlgorithm.RSA_SHA384';
  readonly value: null;
} | {
  readonly kind: 'SamlSignatureAlgorithm.RSA_SHA512';
  readonly value: null;
};
export type SavedReply = {
  /** The Node ID of the SavedReply object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SavedReply'];
};
export type SavedReplyConnection = SavedReplyConnection__entity;
export type SavedReplyEdge = SavedReplyEdge__entity;
export type SavedReplyOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order saved replies by. */
  readonly field: SavedReplyOrderField;
} & {
  readonly [nominal]: readonly ['SavedReplyOrder'];
};
export type SavedReplyOrderField = {
  readonly kind: 'SavedReplyOrderField.UPDATED_AT';
  readonly value: null;
};
export type SearchResultItemConnection = SearchResultItemConnection__entity;
export type SearchResultItemEdge = SearchResultItemEdge__entity;
export type SearchType = {
  readonly kind: 'SearchType.DISCUSSION';
  readonly value: null;
} | {
  readonly kind: 'SearchType.ISSUE';
  readonly value: null;
} | {
  readonly kind: 'SearchType.ISSUE_ADVANCED';
  readonly value: null;
} | {
  readonly kind: 'SearchType.ISSUE_HYBRID';
  readonly value: null;
} | {
  readonly kind: 'SearchType.ISSUE_SEMANTIC';
  readonly value: null;
} | {
  readonly kind: 'SearchType.REPOSITORY';
  readonly value: null;
} | {
  readonly kind: 'SearchType.USER';
  readonly value: null;
};
export type SecurityAdvisory = {
  /** The Node ID of the SecurityAdvisory object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SecurityAdvisory'];
};
export type SecurityAdvisoryClassification = {
  readonly kind: 'SecurityAdvisoryClassification.GENERAL';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryClassification.MALWARE';
  readonly value: null;
};
export type SecurityAdvisoryConnection = SecurityAdvisoryConnection__entity;
export type SecurityAdvisoryEcosystem = {
  readonly kind: 'SecurityAdvisoryEcosystem.ACTIONS';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.COMPOSER';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.ERLANG';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.GO';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.MAVEN';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.NPM';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.NUGET';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.PIP';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.PUB';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.RUBYGEMS';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.RUST';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryEcosystem.SWIFT';
  readonly value: null;
};
export type SecurityAdvisoryEdge = SecurityAdvisoryEdge__entity;
export type SecurityAdvisoryIdentifier = SecurityAdvisoryIdentifier__entity;
export type SecurityAdvisoryIdentifierFilter = {
  /** The identifier type. */
  readonly type: SecurityAdvisoryIdentifierType;
  /** The identifier string. Supports exact or partial matching. */
  readonly value: string;
} & {
  readonly [nominal]: readonly ['SecurityAdvisoryIdentifierFilter'];
};
export type SecurityAdvisoryIdentifierType = {
  readonly kind: 'SecurityAdvisoryIdentifierType.CVE';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryIdentifierType.GHSA';
  readonly value: null;
};
export type SecurityAdvisoryOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order security advisories by. */
  readonly field: SecurityAdvisoryOrderField;
} & {
  readonly [nominal]: readonly ['SecurityAdvisoryOrder'];
};
export type SecurityAdvisoryOrderField = {
  readonly kind: 'SecurityAdvisoryOrderField.EPSS_PERCENTAGE';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryOrderField.EPSS_PERCENTILE';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryOrderField.PUBLISHED_AT';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisoryOrderField.UPDATED_AT';
  readonly value: null;
};
export type SecurityAdvisoryPackage = SecurityAdvisoryPackage__entity;
export type SecurityAdvisoryPackageVersion =
  SecurityAdvisoryPackageVersion__entity;
export type SecurityAdvisoryReference = SecurityAdvisoryReference__entity;
export type SecurityAdvisorySeverity = {
  readonly kind: 'SecurityAdvisorySeverity.CRITICAL';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisorySeverity.HIGH';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisorySeverity.LOW';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisorySeverity.MODERATE';
  readonly value: null;
} | {
  readonly kind: 'SecurityAdvisorySeverity.UNKNOWN';
  readonly value: null;
};
export type SecurityVulnerability = SecurityVulnerability__entity;
export type SecurityVulnerabilityConnection =
  SecurityVulnerabilityConnection__entity;
export type SecurityVulnerabilityEdge = SecurityVulnerabilityEdge__entity;
export type SecurityVulnerabilityOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order security vulnerabilities by. */
  readonly field: SecurityVulnerabilityOrderField;
} & {
  readonly [nominal]: readonly ['SecurityVulnerabilityOrder'];
};
export type SecurityVulnerabilityOrderField = {
  readonly kind: 'SecurityVulnerabilityOrderField.UPDATED_AT';
  readonly value: null;
};
export type SetEnterpriseIdentityProviderPayload =
  SetEnterpriseIdentityProviderPayload__entity;
export type SetIssueFieldValueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The issue fields to set on the issue. */
  readonly issueFields: ReadonlyArray<IssueFieldCreateOrUpdateInput>;
  /** The ID of the Issue to set the field value on. */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['SetIssueFieldValueInput'];
};
export type SetIssueFieldValuePayload = SetIssueFieldValuePayload__entity;
export type SetIssueStatusInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue this issue duplicates. Required when closing an issue as a duplicate. */
  readonly duplicateIssueId: Option<string>;
  /** The ID of the issue to update. */
  readonly issueId: string;
  /** The ID of the planning status to set. */
  readonly statusId: string;
} & {
  readonly [nominal]: readonly ['SetIssueStatusInput'];
};
export type SetIssueStatusPayload = SetIssueStatusPayload__entity;
export type SetOrganizationInteractionLimitInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** When this limit should expire. */
  readonly expiry: Option<RepositoryInteractionLimitExpiry>;
  /** The limit to set. */
  readonly limit: RepositoryInteractionLimit;
  /** The ID of the organization to set a limit for. */
  readonly organizationId: string;
} & {
  readonly [nominal]: readonly ['SetOrganizationInteractionLimitInput'];
};
export type SetOrganizationInteractionLimitPayload =
  SetOrganizationInteractionLimitPayload__entity;
export type SetRepositoryCustomPropertyValuesPayload =
  SetRepositoryCustomPropertyValuesPayload__entity;
export type SetRepositoryInteractionLimitInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** When this limit should expire. */
  readonly expiry: Option<RepositoryInteractionLimitExpiry>;
  /** The limit to set. */
  readonly limit: RepositoryInteractionLimit;
  /** The ID of the repository to set a limit for. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['SetRepositoryInteractionLimitInput'];
};
export type SetRepositoryInteractionLimitPayload =
  SetRepositoryInteractionLimitPayload__entity;
export type SetUserInteractionLimitInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** When this limit should expire. */
  readonly expiry: Option<RepositoryInteractionLimitExpiry>;
  /** The limit to set. */
  readonly limit: RepositoryInteractionLimit;
  /** The ID of the user to set a limit for. */
  readonly userId: string;
} & {
  readonly [nominal]: readonly ['SetUserInteractionLimitInput'];
};
export type SetUserInteractionLimitPayload =
  SetUserInteractionLimitPayload__entity;
export type SmimeSignature = SmimeSignature__entity;
export type SocialAccount = SocialAccount__entity;
export type SocialAccountConnection = SocialAccountConnection__entity;
export type SocialAccountEdge = SocialAccountEdge__entity;
export type SocialAccountProvider = {
  readonly kind: 'SocialAccountProvider.BLUESKY';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.FACEBOOK';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.GENERIC';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.HOMETOWN';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.INSTAGRAM';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.LINKEDIN';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.MASTODON';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.NPM';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.REDDIT';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.THREADS';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.TWITCH';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.TWITTER';
  readonly value: null;
} | {
  readonly kind: 'SocialAccountProvider.YOUTUBE';
  readonly value: null;
};
export type SourcePosition = {
  readonly column: number;
  readonly line: number;
} & {
  readonly [nominal]: readonly ['SourcePosition'];
};
export type SponsorAndLifetimeValue = SponsorAndLifetimeValue__entity;
export type SponsorAndLifetimeValueConnection =
  SponsorAndLifetimeValueConnection__entity;
export type SponsorAndLifetimeValueEdge = SponsorAndLifetimeValueEdge__entity;
export type SponsorAndLifetimeValueOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order results by. */
  readonly field: SponsorAndLifetimeValueOrderField;
} & {
  readonly [nominal]: readonly ['SponsorAndLifetimeValueOrder'];
};
export type SponsorAndLifetimeValueOrderField = {
  readonly kind: 'SponsorAndLifetimeValueOrderField.LIFETIME_VALUE';
  readonly value: null;
} | {
  readonly kind: 'SponsorAndLifetimeValueOrderField.SPONSOR_LOGIN';
  readonly value: null;
} | {
  readonly kind: 'SponsorAndLifetimeValueOrderField.SPONSOR_RELEVANCE';
  readonly value: null;
};
export type SponsorConnection = SponsorConnection__entity;
export type SponsorEdge = SponsorEdge__entity;
export type SponsorOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order sponsor entities by. */
  readonly field: SponsorOrderField;
} & {
  readonly [nominal]: readonly ['SponsorOrder'];
};
export type SponsorOrderField = {
  readonly kind: 'SponsorOrderField.LOGIN';
  readonly value: null;
} | {
  readonly kind: 'SponsorOrderField.RELEVANCE';
  readonly value: null;
};
export type SponsorableItemConnection = SponsorableItemConnection__entity;
export type SponsorableItemEdge = SponsorableItemEdge__entity;
export type SponsorableOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order sponsorable entities by. */
  readonly field: SponsorableOrderField;
} & {
  readonly [nominal]: readonly ['SponsorableOrder'];
};
export type SponsorableOrderField = {
  readonly kind: 'SponsorableOrderField.LOGIN';
  readonly value: null;
};
export type SponsorsActivity = {
  /** The Node ID of the SponsorsActivity object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SponsorsActivity'];
};
export type SponsorsActivityAction = {
  readonly kind: 'SponsorsActivityAction.CANCELLED_SPONSORSHIP';
  readonly value: null;
} | {
  readonly kind: 'SponsorsActivityAction.NEW_SPONSORSHIP';
  readonly value: null;
} | {
  readonly kind: 'SponsorsActivityAction.PENDING_CHANGE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsActivityAction.REFUND';
  readonly value: null;
} | {
  readonly kind: 'SponsorsActivityAction.SPONSOR_MATCH_DISABLED';
  readonly value: null;
} | {
  readonly kind: 'SponsorsActivityAction.TIER_CHANGE';
  readonly value: null;
};
export type SponsorsActivityConnection = SponsorsActivityConnection__entity;
export type SponsorsActivityEdge = SponsorsActivityEdge__entity;
export type SponsorsActivityOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order activity by. */
  readonly field: SponsorsActivityOrderField;
} & {
  readonly [nominal]: readonly ['SponsorsActivityOrder'];
};
export type SponsorsActivityOrderField = {
  readonly kind: 'SponsorsActivityOrderField.TIMESTAMP';
  readonly value: null;
};
export type SponsorsActivityPeriod = {
  readonly kind: 'SponsorsActivityPeriod.ALL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsActivityPeriod.DAY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsActivityPeriod.MONTH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsActivityPeriod.WEEK';
  readonly value: null;
};
export type SponsorsCountryOrRegionCode = {
  readonly kind: 'SponsorsCountryOrRegionCode.AD';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AF';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AQ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AU';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AW';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AX';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.AZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BB';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BD';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BF';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BJ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BQ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BV';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BW';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.BZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CC';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CD';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CF';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CK';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CV';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CW';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CX';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.CZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.DE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.DJ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.DK';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.DM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.DO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.DZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.EC';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.EE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.EG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.EH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ER';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ES';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ET';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.FI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.FJ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.FK';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.FM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.FO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.FR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GB';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GD';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GF';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GP';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GQ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GU';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GW';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.GY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.HK';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.HM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.HN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.HR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.HT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.HU';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ID';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.IE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.IL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.IM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.IN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.IO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.IQ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.IR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.IS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.IT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.JE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.JM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.JO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.JP';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KW';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.KZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LB';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LC';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LK';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LU';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LV';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.LY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MC';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MD';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ME';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MF';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MK';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ML';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MP';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MQ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MU';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MV';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MW';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MX';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.MZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NC';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NF';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NP';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NU';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.NZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.OM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PF';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PK';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PW';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.PY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.QA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.RE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.RO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.RS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.RU';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.RW';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SB';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SC';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SD';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SJ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SK';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ST';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SV';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SX';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.SZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TC';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TD';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TF';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TH';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TJ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TK';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TL';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TO';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TR';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TV';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TW';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.TZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.UA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.UG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.UM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.US';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.UY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.UZ';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.VA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.VC';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.VE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.VG';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.VI';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.VN';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.VU';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.WF';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.WS';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.YE';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.YT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ZA';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ZM';
  readonly value: null;
} | {
  readonly kind: 'SponsorsCountryOrRegionCode.ZW';
  readonly value: null;
};
export type SponsorsGoal = SponsorsGoal__entity;
export type SponsorsGoalKind = {
  readonly kind: 'SponsorsGoalKind.MONTHLY_SPONSORSHIP_AMOUNT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsGoalKind.TOTAL_SPONSORS_COUNT';
  readonly value: null;
};
export type SponsorsListing = {
  /** The Node ID of the SponsorsListing object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SponsorsListing'];
};
export type SponsorsListingFeaturedItem = {
  /** The Node ID of the SponsorsListingFeaturedItem object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SponsorsListingFeaturedItem'];
};
export type SponsorsListingFeaturedItemFeatureableType = {
  readonly kind: 'SponsorsListingFeaturedItemFeatureableType.REPOSITORY';
  readonly value: null;
} | {
  readonly kind: 'SponsorsListingFeaturedItemFeatureableType.USER';
  readonly value: null;
};
export type SponsorsTier = {
  /** The Node ID of the SponsorsTier object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SponsorsTier'];
};
export type SponsorsTierAdminInfo = SponsorsTierAdminInfo__entity;
export type SponsorsTierConnection = SponsorsTierConnection__entity;
export type SponsorsTierEdge = SponsorsTierEdge__entity;
export type SponsorsTierOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order tiers by. */
  readonly field: SponsorsTierOrderField;
} & {
  readonly [nominal]: readonly ['SponsorsTierOrder'];
};
export type SponsorsTierOrderField = {
  readonly kind: 'SponsorsTierOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'SponsorsTierOrderField.MONTHLY_PRICE_IN_CENTS';
  readonly value: null;
};
export type Sponsorship = {
  /** The Node ID of the Sponsorship object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Sponsorship'];
};
export type SponsorshipConnection = SponsorshipConnection__entity;
export type SponsorshipEdge = SponsorshipEdge__entity;
export type SponsorshipNewsletter = {
  /** The Node ID of the SponsorshipNewsletter object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SponsorshipNewsletter'];
};
export type SponsorshipNewsletterConnection =
  SponsorshipNewsletterConnection__entity;
export type SponsorshipNewsletterEdge = SponsorshipNewsletterEdge__entity;
export type SponsorshipNewsletterOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order sponsorship newsletters by. */
  readonly field: SponsorshipNewsletterOrderField;
} & {
  readonly [nominal]: readonly ['SponsorshipNewsletterOrder'];
};
export type SponsorshipNewsletterOrderField = {
  readonly kind: 'SponsorshipNewsletterOrderField.CREATED_AT';
  readonly value: null;
};
export type SponsorshipOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order sponsorship by. */
  readonly field: SponsorshipOrderField;
} & {
  readonly [nominal]: readonly ['SponsorshipOrder'];
};
export type SponsorshipOrderField = {
  readonly kind: 'SponsorshipOrderField.CREATED_AT';
  readonly value: null;
};
export type SponsorshipPaymentSource = {
  readonly kind: 'SponsorshipPaymentSource.GITHUB';
  readonly value: null;
} | {
  readonly kind: 'SponsorshipPaymentSource.PATREON';
  readonly value: null;
};
export type SponsorshipPrivacy = {
  readonly kind: 'SponsorshipPrivacy.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'SponsorshipPrivacy.PUBLIC';
  readonly value: null;
};
export type SquashMergeCommitMessage = {
  readonly kind: 'SquashMergeCommitMessage.BLANK';
  readonly value: null;
} | {
  readonly kind: 'SquashMergeCommitMessage.COMMIT_MESSAGES';
  readonly value: null;
} | {
  readonly kind: 'SquashMergeCommitMessage.PR_BODY';
  readonly value: null;
};
export type SquashMergeCommitTitle = {
  readonly kind: 'SquashMergeCommitTitle.COMMIT_OR_PR_TITLE';
  readonly value: null;
} | {
  readonly kind: 'SquashMergeCommitTitle.PR_TITLE';
  readonly value: null;
};
export type SshSignature = SshSignature__entity;
export type StarOrder = {
  /** The direction in which to order nodes. */
  readonly direction: OrderDirection;
  /** The field in which to order nodes by. */
  readonly field: StarOrderField;
} & {
  readonly [nominal]: readonly ['StarOrder'];
};
export type StarOrderField = {
  readonly kind: 'StarOrderField.STARRED_AT';
  readonly value: null;
};
export type StargazerConnection = StargazerConnection__entity;
export type StargazerEdge = StargazerEdge__entity;
export type StarredRepositoryConnection = StarredRepositoryConnection__entity;
export type StarredRepositoryEdge = StarredRepositoryEdge__entity;
export type StartOrganizationMigrationPayload =
  StartOrganizationMigrationPayload__entity;
export type StartRepositoryMigrationPayload =
  StartRepositoryMigrationPayload__entity;
export type Status = {
  /** The Node ID of the Status object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Status'];
};
export type StatusCheckConfiguration = StatusCheckConfiguration__entity;
export type StatusCheckConfigurationInput = {
  /** The status check context name that must be present on the commit. */
  readonly context: string;
  /** The optional integration ID that this status check must originate from. */
  readonly integrationId: Option<number>;
} & {
  readonly [nominal]: readonly ['StatusCheckConfigurationInput'];
};
export type StatusCheckRollup = {
  /** The Node ID of the StatusCheckRollup object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['StatusCheckRollup'];
};
export type StatusCheckRollupContextConnection =
  StatusCheckRollupContextConnection__entity;
export type StatusCheckRollupContextEdge = StatusCheckRollupContextEdge__entity;
export type StatusContext = {
  /** The Node ID of the StatusContext object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['StatusContext'];
};
export type StatusContextStateCount = StatusContextStateCount__entity;
export type StatusState = {
  readonly kind: 'StatusState.ERROR';
  readonly value: null;
} | {
  readonly kind: 'StatusState.EXPECTED';
  readonly value: null;
} | {
  readonly kind: 'StatusState.FAILURE';
  readonly value: null;
} | {
  readonly kind: 'StatusState.PENDING';
  readonly value: null;
} | {
  readonly kind: 'StatusState.SUCCESS';
  readonly value: null;
};
export type StripeConnectAccount = StripeConnectAccount__entity;
export type SubIssueAddedEvent = {
  /** The Node ID of the SubIssueAddedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SubIssueAddedEvent'];
};
export type SubIssueRemovedEvent = {
  /** The Node ID of the SubIssueRemovedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SubIssueRemovedEvent'];
};
export type SubIssuesSummary = SubIssuesSummary__entity;
export type SubmitPullRequestReviewInput = {
  /** The text field to set on the Pull Request Review. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The event to send to the Pull Request Review. */
  readonly event: PullRequestReviewEvent;
  /** The Pull Request ID to submit any pending reviews. */
  readonly pullRequestId: Option<string>;
  /** The Pull Request Review ID to submit. */
  readonly pullRequestReviewId: Option<string>;
} & {
  readonly [nominal]: readonly ['SubmitPullRequestReviewInput'];
};
export type SubmitPullRequestReviewPayload =
  SubmitPullRequestReviewPayload__entity;
export type Submodule = Submodule__entity;
export type SubmoduleConnection = SubmoduleConnection__entity;
export type SubmoduleEdge = SubmoduleEdge__entity;
export type SubscribedEvent = {
  /** The Node ID of the SubscribedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['SubscribedEvent'];
};
export type SubscriptionState = {
  readonly kind: 'SubscriptionState.IGNORED';
  readonly value: null;
} | {
  readonly kind: 'SubscriptionState.SUBSCRIBED';
  readonly value: null;
} | {
  readonly kind: 'SubscriptionState.UNSUBSCRIBED';
  readonly value: null;
};
export type SuggestedReviewer = SuggestedReviewer__entity;
export type SuggestedReviewerActor = SuggestedReviewerActor__entity;
export type SuggestedReviewerActorConnection =
  SuggestedReviewerActorConnection__entity;
export type SuggestedReviewerActorEdge = SuggestedReviewerActorEdge__entity;
export type Tag = {
  /** The Node ID of the Tag object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Tag'];
};
export type TagNamePatternParameters = TagNamePatternParameters__entity;
export type TagNamePatternParametersInput = Type4__Option & {
  readonly [nominal]: readonly ['TagNamePatternParametersInput'];
};
export type Team = {
  /** The Node ID of the Team object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Team'];
};
export type TeamAddMemberAuditEntry = {
  /** The Node ID of the TeamAddMemberAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['TeamAddMemberAuditEntry'];
};
export type TeamAddRepositoryAuditEntry = {
  /** The Node ID of the TeamAddRepositoryAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['TeamAddRepositoryAuditEntry'];
};
export type TeamChangeParentTeamAuditEntry = {
  /** The Node ID of the TeamChangeParentTeamAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['TeamChangeParentTeamAuditEntry'];
};
export type TeamConnection = TeamConnection__entity;
export type TeamEdge = TeamEdge__entity;
export type TeamMemberConnection = TeamMemberConnection__entity;
export type TeamMemberEdge = TeamMemberEdge__entity;
export type TeamMemberOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order team members by. */
  readonly field: TeamMemberOrderField;
} & {
  readonly [nominal]: readonly ['TeamMemberOrder'];
};
export type TeamMemberOrderField = {
  readonly kind: 'TeamMemberOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'TeamMemberOrderField.LOGIN';
  readonly value: null;
};
export type TeamMemberRole = {
  readonly kind: 'TeamMemberRole.MAINTAINER';
  readonly value: null;
} | {
  readonly kind: 'TeamMemberRole.MEMBER';
  readonly value: null;
};
export type TeamMembershipType = {
  readonly kind: 'TeamMembershipType.ALL';
  readonly value: null;
} | {
  readonly kind: 'TeamMembershipType.CHILD_TEAM';
  readonly value: null;
} | {
  readonly kind: 'TeamMembershipType.IMMEDIATE';
  readonly value: null;
};
export type TeamNotificationSetting = {
  readonly kind: 'TeamNotificationSetting.NOTIFICATIONS_DISABLED';
  readonly value: null;
} | {
  readonly kind: 'TeamNotificationSetting.NOTIFICATIONS_ENABLED';
  readonly value: null;
};
export type TeamOrder = {
  /** The direction in which to order nodes. */
  readonly direction: OrderDirection;
  /** The field in which to order nodes by. */
  readonly field: TeamOrderField;
} & {
  readonly [nominal]: readonly ['TeamOrder'];
};
export type TeamOrderField = {
  readonly kind: 'TeamOrderField.NAME';
  readonly value: null;
};
export type TeamPrivacy = {
  readonly kind: 'TeamPrivacy.SECRET';
  readonly value: null;
} | {
  readonly kind: 'TeamPrivacy.VISIBLE';
  readonly value: null;
};
export type TeamRemoveMemberAuditEntry = {
  /** The Node ID of the TeamRemoveMemberAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['TeamRemoveMemberAuditEntry'];
};
export type TeamRemoveRepositoryAuditEntry = {
  /** The Node ID of the TeamRemoveRepositoryAuditEntry object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['TeamRemoveRepositoryAuditEntry'];
};
export type TeamRepositoryConnection = TeamRepositoryConnection__entity;
export type TeamRepositoryEdge = TeamRepositoryEdge__entity;
export type TeamRepositoryOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order repositories by. */
  readonly field: TeamRepositoryOrderField;
} & {
  readonly [nominal]: readonly ['TeamRepositoryOrder'];
};
export type TeamRepositoryOrderField = {
  readonly kind: 'TeamRepositoryOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'TeamRepositoryOrderField.NAME';
  readonly value: null;
} | {
  readonly kind: 'TeamRepositoryOrderField.PERMISSION';
  readonly value: null;
} | {
  readonly kind: 'TeamRepositoryOrderField.PUSHED_AT';
  readonly value: null;
} | {
  readonly kind: 'TeamRepositoryOrderField.STARGAZERS';
  readonly value: null;
} | {
  readonly kind: 'TeamRepositoryOrderField.UPDATED_AT';
  readonly value: null;
};
export type TeamReviewAssignmentAlgorithm = {
  readonly kind: 'TeamReviewAssignmentAlgorithm.LOAD_BALANCE';
  readonly value: null;
} | {
  readonly kind: 'TeamReviewAssignmentAlgorithm.ROUND_ROBIN';
  readonly value: null;
};
export type TeamRole = {
  readonly kind: 'TeamRole.ADMIN';
  readonly value: null;
} | {
  readonly kind: 'TeamRole.MEMBER';
  readonly value: null;
};
export type TextMatch = TextMatch__entity;
export type TextMatchHighlight = TextMatchHighlight__entity;
export type ThreadSubscriptionFormAction = {
  readonly kind: 'ThreadSubscriptionFormAction.NONE';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionFormAction.SUBSCRIBE';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionFormAction.UNSUBSCRIBE';
  readonly value: null;
};
export type ThreadSubscriptionState = {
  readonly kind: 'ThreadSubscriptionState.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionState.IGNORING_LIST';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionState.IGNORING_THREAD';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionState.NONE';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionState.SUBSCRIBED_TO_LIST';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionState.SUBSCRIBED_TO_THREAD';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionState.SUBSCRIBED_TO_THREAD_EVENTS';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionState.SUBSCRIBED_TO_THREAD_TYPE';
  readonly value: null;
} | {
  readonly kind: 'ThreadSubscriptionState.UNAVAILABLE';
  readonly value: null;
};
export type Topic = {
  /** The Node ID of the Topic object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Topic'];
};
export type TopicSuggestionDeclineReason = {
  readonly kind: 'TopicSuggestionDeclineReason.NOT_RELEVANT';
  readonly value: null;
} | {
  readonly kind: 'TopicSuggestionDeclineReason.PERSONAL_PREFERENCE';
  readonly value: null;
} | {
  readonly kind: 'TopicSuggestionDeclineReason.TOO_GENERAL';
  readonly value: null;
} | {
  readonly kind: 'TopicSuggestionDeclineReason.TOO_SPECIFIC';
  readonly value: null;
};
export type TrackedIssueStates = {
  readonly kind: 'TrackedIssueStates.CLOSED';
  readonly value: null;
} | {
  readonly kind: 'TrackedIssueStates.OPEN';
  readonly value: null;
};
export type TransferEnterpriseOrganizationInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise where the organization should be transferred. */
  readonly destinationEnterpriseId: string;
  /** The ID of the organization to transfer. */
  readonly organizationId: string;
} & {
  readonly [nominal]: readonly ['TransferEnterpriseOrganizationInput'];
};
export type TransferEnterpriseOrganizationPayload =
  TransferEnterpriseOrganizationPayload__entity;
export type TransferIssueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Whether to create labels if they don't exist in the target repository (matched by name) */
  readonly createLabelsIfMissing: Option<boolean>;
  /** The Node ID of the issue to be transferred */
  readonly issueId: string;
  /** The Node ID of the repository the issue should be transferred to */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['TransferIssueInput'];
};
export type TransferIssuePayload = TransferIssuePayload__entity;
export type TransferredEvent = {
  /** The Node ID of the TransferredEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['TransferredEvent'];
};
export type Tree = {
  /** The Node ID of the Tree object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Tree'];
};
export type TreeEntry = TreeEntry__entity;
export type TwoFactorCredentialSecurityType = {
  readonly kind: 'TwoFactorCredentialSecurityType.DISABLED';
  readonly value: null;
} | {
  readonly kind: 'TwoFactorCredentialSecurityType.INSECURE';
  readonly value: null;
} | {
  readonly kind: 'TwoFactorCredentialSecurityType.SECURE';
  readonly value: null;
};
export type UnarchiveProjectV2ItemInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the ProjectV2Item to unarchive. */
  readonly itemId: string;
  /** The ID of the Project to archive the item from. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['UnarchiveProjectV2ItemInput'];
};
export type UnarchiveProjectV2ItemPayload =
  UnarchiveProjectV2ItemPayload__entity;
export type UnarchivePullRequestInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pull request to unarchive. */
  readonly pullRequestId: string;
} & {
  readonly [nominal]: readonly ['UnarchivePullRequestInput'];
};
export type UnarchivePullRequestPayload = UnarchivePullRequestPayload__entity;
export type UnarchiveRepositoryInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the repository to unarchive. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['UnarchiveRepositoryInput'];
};
export type UnarchiveRepositoryPayload = UnarchiveRepositoryPayload__entity;
export type UnassignedEvent = {
  /** The Node ID of the UnassignedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UnassignedEvent'];
};
export type UnfollowOrganizationInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the organization to unfollow. */
  readonly organizationId: string;
} & {
  readonly [nominal]: readonly ['UnfollowOrganizationInput'];
};
export type UnfollowOrganizationPayload = UnfollowOrganizationPayload__entity;
export type UnfollowUserInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the user to unfollow. */
  readonly userId: string;
} & {
  readonly [nominal]: readonly ['UnfollowUserInput'];
};
export type UnfollowUserPayload = UnfollowUserPayload__entity;
export type UnknownSignature = UnknownSignature__entity;
export type UnlabeledEvent = {
  /** The Node ID of the UnlabeledEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UnlabeledEvent'];
};
export type UnlinkProjectV2FromRepositoryInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the project to unlink from the repository. */
  readonly projectId: string;
  /** The ID of the repository to unlink from the project. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['UnlinkProjectV2FromRepositoryInput'];
};
export type UnlinkProjectV2FromRepositoryPayload =
  UnlinkProjectV2FromRepositoryPayload__entity;
export type UnlinkProjectV2FromTeamInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the project to unlink from the team. */
  readonly projectId: string;
  /** The ID of the team to unlink from the project. */
  readonly teamId: string;
} & {
  readonly [nominal]: readonly ['UnlinkProjectV2FromTeamInput'];
};
export type UnlinkProjectV2FromTeamPayload =
  UnlinkProjectV2FromTeamPayload__entity;
export type UnlinkRepositoryFromProjectInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Project linked to the Repository. */
  readonly projectId: string;
  /** The ID of the Repository linked to the Project. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['UnlinkRepositoryFromProjectInput'];
};
export type UnlinkRepositoryFromProjectPayload =
  UnlinkRepositoryFromProjectPayload__entity;
export type UnlockLockableInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the item to be unlocked. */
  readonly lockableId: string;
} & {
  readonly [nominal]: readonly ['UnlockLockableInput'];
};
export type UnlockLockablePayload = UnlockLockablePayload__entity;
export type UnlockedEvent = {
  /** The Node ID of the UnlockedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UnlockedEvent'];
};
export type UnmarkDiscussionCommentAsAnswerInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the discussion comment to unmark as an answer. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UnmarkDiscussionCommentAsAnswerInput'];
};
export type UnmarkDiscussionCommentAsAnswerPayload =
  UnmarkDiscussionCommentAsAnswerPayload__entity;
export type UnmarkFileAsViewedInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The path of the file to mark as unviewed */
  readonly path: string;
  /** The Node ID of the pull request. */
  readonly pullRequestId: string;
} & {
  readonly [nominal]: readonly ['UnmarkFileAsViewedInput'];
};
export type UnmarkFileAsViewedPayload = UnmarkFileAsViewedPayload__entity;
export type UnmarkIssueAsDuplicateInput = {
  /** ID of the issue or pull request currently considered canonical/authoritative/original. */
  readonly canonicalId: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** ID of the issue or pull request currently marked as a duplicate. */
  readonly duplicateId: string;
} & {
  readonly [nominal]: readonly ['UnmarkIssueAsDuplicateInput'];
};
export type UnmarkIssueAsDuplicatePayload =
  UnmarkIssueAsDuplicatePayload__entity;
export type UnmarkProjectV2AsTemplateInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Project to unmark as a template. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['UnmarkProjectV2AsTemplateInput'];
};
export type UnmarkProjectV2AsTemplatePayload =
  UnmarkProjectV2AsTemplatePayload__entity;
export type UnmarkedAsDuplicateEvent = {
  /** The Node ID of the UnmarkedAsDuplicateEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UnmarkedAsDuplicateEvent'];
};
export type UnminimizeCommentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the subject to modify. */
  readonly subjectId: string;
} & {
  readonly [nominal]: readonly ['UnminimizeCommentInput'];
};
export type UnminimizeCommentPayload = UnminimizeCommentPayload__entity;
export type UnpinIssueCommentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Issue Comment to unpin. Comment pinning is not supported on Pull Requests. */
  readonly issueCommentId: string;
} & {
  readonly [nominal]: readonly ['UnpinIssueCommentInput'];
};
export type UnpinIssueCommentPayload = UnpinIssueCommentPayload__entity;
export type UnpinIssueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue to be unpinned */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['UnpinIssueInput'];
};
export type UnpinIssuePayload = UnpinIssuePayload__entity;
export type UnpinnedEvent = {
  /** The Node ID of the UnpinnedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UnpinnedEvent'];
};
export type UnresolveReviewThreadInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the thread to unresolve */
  readonly threadId: string;
} & {
  readonly [nominal]: readonly ['UnresolveReviewThreadInput'];
};
export type UnresolveReviewThreadPayload = UnresolveReviewThreadPayload__entity;
export type UnsubscribedEvent = {
  /** The Node ID of the UnsubscribedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UnsubscribedEvent'];
};
export type UpdateBranchProtectionRuleInput = {
  /** Can this branch be deleted. */
  readonly allowsDeletions: Option<boolean>;
  /** Are force pushes allowed on this branch. */
  readonly allowsForcePushes: Option<boolean>;
  /** Is branch creation a protected operation. */
  readonly blocksCreations: Option<boolean>;
  /** The global relay id of the branch protection rule to be updated. */
  readonly branchProtectionRuleId: string;
  /** A list of User, Team, or App IDs allowed to bypass force push targeting matching branches. */
  readonly bypassForcePushActorIds: Type1__Option;
  /** A list of User, Team, or App IDs allowed to bypass pull requests targeting matching branches. */
  readonly bypassPullRequestActorIds: Type1__Option;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Will new commits pushed to matching branches dismiss pull request review approvals. */
  readonly dismissesStaleReviews: Option<boolean>;
  /** Can admins override branch protection. */
  readonly isAdminEnforced: Option<boolean>;
  /**
   * Whether users can pull changes from upstream when the branch is locked. Set to
   * `true` to allow fork syncing. Set to `false` to prevent fork syncing.
   */
  readonly lockAllowsFetchAndMerge: Option<boolean>;
  /** Whether to set the branch as read-only. If this is true, users will not be able to push to the branch. */
  readonly lockBranch: Option<boolean>;
  /** The glob-like pattern used to determine matching branches. */
  readonly pattern: Option<string>;
  /** A list of User, Team, or App IDs allowed to push to matching branches. */
  readonly pushActorIds: Type1__Option;
  /** Whether the most recent push must be approved by someone other than the person who pushed it */
  readonly requireLastPushApproval: Option<boolean>;
  /** Number of approving reviews required to update matching branches. */
  readonly requiredApprovingReviewCount: Option<number>;
  /** The list of required deployment environments */
  readonly requiredDeploymentEnvironments: Type1__Option;
  /** List of required status check contexts that must pass for commits to be accepted to matching branches. */
  readonly requiredStatusCheckContexts: Type1__Option;
  /** The list of required status checks */
  readonly requiredStatusChecks: Type5__RequiredStatusCheckInput;
  /** Are approving reviews required to update matching branches. */
  readonly requiresApprovingReviews: Option<boolean>;
  /** Are reviews from code owners required to update matching branches. */
  readonly requiresCodeOwnerReviews: Option<boolean>;
  /** Are commits required to be signed. */
  readonly requiresCommitSignatures: Option<boolean>;
  /** Are conversations required to be resolved before merging. */
  readonly requiresConversationResolution: Option<boolean>;
  /** Are successful deployments required before merging. */
  readonly requiresDeployments: Option<boolean>;
  /** Are merge commits prohibited from being pushed to this branch. */
  readonly requiresLinearHistory: Option<boolean>;
  /** Are status checks required to update matching branches. */
  readonly requiresStatusChecks: Option<boolean>;
  /** Are branches required to be up to date before merging. */
  readonly requiresStrictStatusChecks: Option<boolean>;
  /** Is pushing to matching branches restricted. */
  readonly restrictsPushes: Option<boolean>;
  /** Is dismissal of pull request reviews restricted. */
  readonly restrictsReviewDismissals: Option<boolean>;
  /** A list of User, Team, or App IDs allowed to dismiss reviews on pull requests targeting matching branches. */
  readonly reviewDismissalActorIds: Type1__Option;
} & {
  readonly [nominal]: readonly ['UpdateBranchProtectionRuleInput'];
};
export type UpdateBranchProtectionRulePayload =
  UpdateBranchProtectionRulePayload__entity;
export type UpdateCheckRunPayload = UpdateCheckRunPayload__entity;
export type UpdateCheckSuitePreferencesInput = {
  /** The check suite preferences to modify. */
  readonly autoTriggerPreferences: ReadonlyArray<
    CheckSuiteAutoTriggerPreference
  >;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the repository. */
  readonly repositoryId: string;
} & {
  readonly [nominal]: readonly ['UpdateCheckSuitePreferencesInput'];
};
export type UpdateCheckSuitePreferencesPayload =
  UpdateCheckSuitePreferencesPayload__entity;
export type UpdateDiscussionCommentInput = {
  /** The new contents of the comment body. */
  readonly body: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the discussion comment to update. */
  readonly commentId: string;
} & {
  readonly [nominal]: readonly ['UpdateDiscussionCommentInput'];
};
export type UpdateDiscussionCommentPayload =
  UpdateDiscussionCommentPayload__entity;
export type UpdateDiscussionInput = {
  /** The new contents of the discussion body. */
  readonly body: Option<string>;
  /** The Node ID of a discussion category within the same repository to change this discussion to. */
  readonly categoryId: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the discussion to update. */
  readonly discussionId: string;
  /** The new discussion title. */
  readonly title: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateDiscussionInput'];
};
export type UpdateDiscussionPayload = UpdateDiscussionPayload__entity;
export type UpdateEnterpriseAdministratorRoleInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Enterprise which the admin belongs to. */
  readonly enterpriseId: string;
  /** The login of a administrator whose role is being changed. */
  readonly login: string;
  /** The new role for the Enterprise administrator. */
  readonly role: EnterpriseAdministratorRole;
} & {
  readonly [nominal]: readonly ['UpdateEnterpriseAdministratorRoleInput'];
};
export type UpdateEnterpriseAdministratorRolePayload =
  UpdateEnterpriseAdministratorRolePayload__entity;
export type UpdateEnterpriseAllowPrivateRepositoryForkingSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the allow private repository forking setting. */
  readonly enterpriseId: string;
  /** The value for the allow private repository forking policy on the enterprise. */
  readonly policyValue: Option<
    EnterpriseAllowPrivateRepositoryForkingPolicyValue
  >;
  /** The value for the allow private repository forking setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseAllowPrivateRepositoryForkingSettingInput',
  ];
};
export type UpdateEnterpriseAllowPrivateRepositoryForkingSettingPayload =
  UpdateEnterpriseAllowPrivateRepositoryForkingSettingPayload__entity;
export type UpdateEnterpriseCopilotCodeReviewPolicyInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise whose policy to update. */
  readonly enterpriseId: string;
  /** The policy to set. Standalone enterprises cannot delegate to organization administrators. */
  readonly policyState: EnterpriseCopilotCodeReviewPolicyState;
} & {
  readonly [nominal]: readonly ['UpdateEnterpriseCopilotCodeReviewPolicyInput'];
};
export type UpdateEnterpriseCopilotCodeReviewPolicyPayload =
  UpdateEnterpriseCopilotCodeReviewPolicyPayload__entity;
export type UpdateEnterpriseDefaultRepositoryPermissionSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the base repository permission setting. */
  readonly enterpriseId: string;
  /** The value for the base repository permission setting on the enterprise. */
  readonly settingValue: EnterpriseDefaultRepositoryPermissionSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseDefaultRepositoryPermissionSettingInput',
  ];
};
export type UpdateEnterpriseDefaultRepositoryPermissionSettingPayload =
  UpdateEnterpriseDefaultRepositoryPermissionSettingPayload__entity;
export type UpdateEnterpriseDeployKeySettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the deploy key setting. */
  readonly enterpriseId: string;
  /** The value for the deploy key setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly ['UpdateEnterpriseDeployKeySettingInput'];
};
export type UpdateEnterpriseDeployKeySettingPayload =
  UpdateEnterpriseDeployKeySettingPayload__entity;
export type UpdateEnterpriseMembersCanChangeRepositoryVisibilitySettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the members can change repository visibility setting. */
  readonly enterpriseId: string;
  /** The value for the members can change repository visibility setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseMembersCanChangeRepositoryVisibilitySettingInput',
  ];
};
export type UpdateEnterpriseMembersCanChangeRepositoryVisibilitySettingPayload =
  UpdateEnterpriseMembersCanChangeRepositoryVisibilitySettingPayload__entity;
export type UpdateEnterpriseMembersCanCreateRepositoriesSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the members can create repositories setting. */
  readonly enterpriseId: string;
  /** Allow members to create internal repositories. Defaults to current value. */
  readonly membersCanCreateInternalRepositories: Option<boolean>;
  /** Allow members to create private repositories. Defaults to current value. */
  readonly membersCanCreatePrivateRepositories: Option<boolean>;
  /** Allow members to create public repositories. Defaults to current value. */
  readonly membersCanCreatePublicRepositories: Option<boolean>;
  /** When false, allow member organizations to set their own repository creation member privileges. */
  readonly membersCanCreateRepositoriesPolicyEnabled: Option<boolean>;
  /**
   * Value for the members can create repositories setting on the enterprise. This
   * or the granular public/private/internal allowed fields (but not both) must be provided.
   */
  readonly settingValue: Option<
    EnterpriseMembersCanCreateRepositoriesSettingValue
  >;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseMembersCanCreateRepositoriesSettingInput',
  ];
};
export type UpdateEnterpriseMembersCanCreateRepositoriesSettingPayload =
  UpdateEnterpriseMembersCanCreateRepositoriesSettingPayload__entity;
export type UpdateEnterpriseMembersCanDeleteIssuesSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the members can delete issues setting. */
  readonly enterpriseId: string;
  /** The value for the members can delete issues setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseMembersCanDeleteIssuesSettingInput',
  ];
};
export type UpdateEnterpriseMembersCanDeleteIssuesSettingPayload =
  UpdateEnterpriseMembersCanDeleteIssuesSettingPayload__entity;
export type UpdateEnterpriseMembersCanDeleteRepositoriesSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the members can delete repositories setting. */
  readonly enterpriseId: string;
  /** The value for the members can delete repositories setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseMembersCanDeleteRepositoriesSettingInput',
  ];
};
export type UpdateEnterpriseMembersCanDeleteRepositoriesSettingPayload =
  UpdateEnterpriseMembersCanDeleteRepositoriesSettingPayload__entity;
export type UpdateEnterpriseMembersCanInviteCollaboratorsSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the members can invite collaborators setting. */
  readonly enterpriseId: string;
  /** The value for the members can invite collaborators setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseMembersCanInviteCollaboratorsSettingInput',
  ];
};
export type UpdateEnterpriseMembersCanInviteCollaboratorsSettingPayload =
  UpdateEnterpriseMembersCanInviteCollaboratorsSettingPayload__entity;
export type UpdateEnterpriseMembersCanMakePurchasesSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the members can make purchases setting. */
  readonly enterpriseId: string;
  /** The value for the members can make purchases setting on the enterprise. */
  readonly settingValue: EnterpriseMembersCanMakePurchasesSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseMembersCanMakePurchasesSettingInput',
  ];
};
export type UpdateEnterpriseMembersCanMakePurchasesSettingPayload =
  UpdateEnterpriseMembersCanMakePurchasesSettingPayload__entity;
export type UpdateEnterpriseMembersCanUpdateProtectedBranchesSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the members can update protected branches setting. */
  readonly enterpriseId: string;
  /** The value for the members can update protected branches setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseMembersCanUpdateProtectedBranchesSettingInput',
  ];
};
export type UpdateEnterpriseMembersCanUpdateProtectedBranchesSettingPayload =
  UpdateEnterpriseMembersCanUpdateProtectedBranchesSettingPayload__entity;
export type UpdateEnterpriseMembersCanViewDependencyInsightsSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the members can view dependency insights setting. */
  readonly enterpriseId: string;
  /** The value for the members can view dependency insights setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseMembersCanViewDependencyInsightsSettingInput',
  ];
};
export type UpdateEnterpriseMembersCanViewDependencyInsightsSettingPayload =
  UpdateEnterpriseMembersCanViewDependencyInsightsSettingPayload__entity;
export type UpdateEnterpriseOrganizationProjectsSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the organization projects setting. */
  readonly enterpriseId: string;
  /** The value for the organization projects setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseOrganizationProjectsSettingInput',
  ];
};
export type UpdateEnterpriseOrganizationProjectsSettingPayload =
  UpdateEnterpriseOrganizationProjectsSettingPayload__entity;
export type UpdateEnterpriseOwnerOrganizationRoleInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Enterprise which the owner belongs to. */
  readonly enterpriseId: string;
  /** The ID of the organization for membership change. */
  readonly organizationId: string;
  /** The role to assume in the organization. */
  readonly organizationRole: RoleInOrganization;
} & {
  readonly [nominal]: readonly ['UpdateEnterpriseOwnerOrganizationRoleInput'];
};
export type UpdateEnterpriseOwnerOrganizationRolePayload =
  UpdateEnterpriseOwnerOrganizationRolePayload__entity;
export type UpdateEnterpriseProfileInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The description of the enterprise. */
  readonly description: Option<string>;
  /** The Enterprise ID to update. */
  readonly enterpriseId: string;
  /** The location of the enterprise. */
  readonly location: Option<string>;
  /** The name of the enterprise. */
  readonly name: Option<string>;
  /** The security contact email address of the enterprise. */
  readonly securityContactEmail: Option<string>;
  /** The URL of the enterprise's website. */
  readonly websiteUrl: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateEnterpriseProfileInput'];
};
export type UpdateEnterpriseProfilePayload =
  UpdateEnterpriseProfilePayload__entity;
export type UpdateEnterpriseRepositoryProjectsSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the repository projects setting. */
  readonly enterpriseId: string;
  /** The value for the repository projects setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledDisabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseRepositoryProjectsSettingInput',
  ];
};
export type UpdateEnterpriseRepositoryProjectsSettingPayload =
  UpdateEnterpriseRepositoryProjectsSettingPayload__entity;
export type UpdateEnterpriseTwoFactorAuthenticationDisallowedMethodsSettingInput =
  & {
    /** A unique identifier for the client performing the mutation. */
    readonly clientMutationId: Option<string>;
    /** The ID of the enterprise on which to set the two-factor authentication disallowed methods setting. */
    readonly enterpriseId: string;
    /** The value for the two-factor authentication disallowed methods setting on the enterprise. */
    readonly settingValue: EnterpriseDisallowedMethodsSettingValue;
  }
  & {
    readonly [nominal]: readonly [
      'UpdateEnterpriseTwoFactorAuthenticationDisallowedMethodsSettingInput',
    ];
  };
export type UpdateEnterpriseTwoFactorAuthenticationDisallowedMethodsSettingPayload =
  UpdateEnterpriseTwoFactorAuthenticationDisallowedMethodsSettingPayload__entity;
export type UpdateEnterpriseTwoFactorAuthenticationRequiredSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the enterprise on which to set the two factor authentication required setting. */
  readonly enterpriseId: string;
  /** The value for the two factor authentication required setting on the enterprise. */
  readonly settingValue: EnterpriseEnabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateEnterpriseTwoFactorAuthenticationRequiredSettingInput',
  ];
};
export type UpdateEnterpriseTwoFactorAuthenticationRequiredSettingPayload =
  UpdateEnterpriseTwoFactorAuthenticationRequiredSettingPayload__entity;
export type UpdateEnvironmentInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The node ID of the environment. */
  readonly environmentId: string;
  /** Whether deployments to this environment can be approved by the user who created the deployment. */
  readonly preventSelfReview: Option<boolean>;
  /** The ids of users or teams that can approve deployments to this environment */
  readonly reviewers: Type1__Option;
  /** The wait timer in minutes. */
  readonly waitTimer: Option<number>;
} & {
  readonly [nominal]: readonly ['UpdateEnvironmentInput'];
};
export type UpdateEnvironmentPayload = UpdateEnvironmentPayload__entity;
export type UpdateIpAllowListEnabledSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the owner on which to set the IP allow list enabled setting. */
  readonly ownerId: string;
  /** The value for the IP allow list enabled setting. */
  readonly settingValue: IpAllowListEnabledSettingValue;
} & {
  readonly [nominal]: readonly ['UpdateIpAllowListEnabledSettingInput'];
};
export type UpdateIpAllowListEnabledSettingPayload =
  UpdateIpAllowListEnabledSettingPayload__entity;
export type UpdateIpAllowListEntryInput = {
  /**
   * An IP address or range of addresses in CIDR notation. Ranges that cover the
   * entire address space, such as `0.0.0.0/0` or `::/0`, are not accepted for
   * organizations or enterprises.
   */
  readonly allowListValue: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the IP allow list entry to update. */
  readonly ipAllowListEntryId: string;
  /** Whether the IP allow list entry is active when an IP allow list is enabled. */
  readonly isActive: boolean;
  /** An optional name for the IP allow list entry. */
  readonly name: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateIpAllowListEntryInput'];
};
export type UpdateIpAllowListEntryPayload =
  UpdateIpAllowListEntryPayload__entity;
export type UpdateIpAllowListForInstalledAppsEnabledSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the owner. */
  readonly ownerId: string;
  /** The value for the IP allow list configuration for installed GitHub Apps setting. */
  readonly settingValue: IpAllowListForInstalledAppsEnabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateIpAllowListForInstalledAppsEnabledSettingInput',
  ];
};
export type UpdateIpAllowListForInstalledAppsEnabledSettingPayload =
  UpdateIpAllowListForInstalledAppsEnabledSettingPayload__entity;
export type UpdateIpAllowListUserLevelEnforcementEnabledSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the owner. */
  readonly ownerId: string;
  /** The value for the IP allow list user-level enforcement enabled setting. */
  readonly settingValue: IpAllowListUserLevelEnforcementEnabledSettingValue;
} & {
  readonly [nominal]: readonly [
    'UpdateIpAllowListUserLevelEnforcementEnabledSettingInput',
  ];
};
export type UpdateIpAllowListUserLevelEnforcementEnabledSettingPayload =
  UpdateIpAllowListUserLevelEnforcementEnabledSettingPayload__entity;
export type UpdateIssueCommentInput = {
  /** The updated text of the comment. */
  readonly body: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the IssueComment to modify. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UpdateIssueCommentInput'];
};
export type UpdateIssueCommentPayload = UpdateIssueCommentPayload__entity;
export type UpdateIssueFieldInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** A description of the issue field. */
  readonly description: Option<string>;
  /** The ID of the issue field to update. */
  readonly id: string;
  /** The name of the issue field. */
  readonly name: Option<string>;
  /** The options for the issue field if applicable. */
  readonly options: Type6__IssueFieldSingleSelectOptionInput;
  /** The visibility of the issue field. */
  readonly visibility: Option<IssueFieldVisibility>;
} & {
  readonly [nominal]: readonly ['UpdateIssueFieldInput'];
};
export type UpdateIssueFieldPayload = UpdateIssueFieldPayload__entity;
export type UpdateIssueFieldValueInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * The field value to update. May include an optional `rationale` or be flagged
   * with `suggest: true` to be stored as a pending suggestion instead of being
   * applied directly.
   */
  readonly issueField: IssueFieldCreateOrUpdateInput;
  /** The ID of the issue. */
  readonly issueId: string;
} & {
  readonly [nominal]: readonly ['UpdateIssueFieldValueInput'];
};
export type UpdateIssueFieldValuePayload = UpdateIssueFieldValuePayload__entity;
export type UpdateIssueInput = {
  /** Configuration for assigning an AI agent to this issue. */
  readonly agentAssignment: Option<AgentAssignmentInput>;
  /** An array of Node IDs of users or bots for this issue. */
  readonly assigneeIds: Type1__Option;
  /**
   * An array of actors to assign to this issue, each with optional rationale or
   * suggest flag. Mutually exclusive with `assigneeIds`.
   */
  readonly assignees: Type2__AssigneeUpdateInput;
  /** The body for the issue description. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the Issue to modify. */
  readonly id: string;
  /** Issue field updates resolved by field and option names. */
  readonly issueFieldUpdates: Option<ReadonlyArray<IssueFieldUpdateInput>>;
  /** The Issue Type to set on this issue, with optional rationale. Mutually exclusive with `issueTypeId`. */
  readonly issueType: Option<IssueTypeUpdateInput>;
  /** The ID of the Issue Type for this issue. */
  readonly issueTypeId: Option<string>;
  /** An array of Node IDs of labels for this issue. */
  readonly labelIds: Type1__Option;
  /** An array of labels to set on this issue, each with optional rationale or suggest flag. Mutually exclusive with `labelIds`. */
  readonly labels: Type3__LabelUpdateInput;
  /** The Node ID of the milestone for this issue. */
  readonly milestoneId: Option<string>;
  /** An array of Node IDs for projects associated with this issue. */
  readonly projectIds: Type1__Option;
  /** The desired issue state. */
  readonly state: Option<IssueState>;
  /** The desired issue state, with optional rationale, state reason, or duplicate reference. Mutually exclusive with `state`. */
  readonly stateInput: Option<IssueStateUpdateInput>;
  /**
   * The Node ID of the planning status to move the issue into. It must be one
   * listed in the owner's planningStatuses. The planning status decides whether
   * the issue is open or closed and why, so the issue is closed or reopened if
   * needed. `state` or `stateInput` can also be sent, but only with the same state
   * and close reason as the planning status, and without `suggest: true`. When the
   * planning status closes the issue, `stateInput.rationale` is used as the close
   * rationale, and a Duplicate planning status takes the issue it duplicates from
   * `stateInput.duplicateIssueId`. The issue's status can't be cleared. Issue
   * statuses are in public preview and subject to change. They're rolling out
   * gradually, so they might not be available in your repositories yet.
   */
  readonly statusId: Option<string>;
  /** The title for the issue. */
  readonly title: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateIssueInput'];
};
export type UpdateIssueIssueTypeInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the issue to update */
  readonly issueId: string;
  /** The ID of the issue type to update on the issue */
  readonly issueTypeId: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateIssueIssueTypeInput'];
};
export type UpdateIssueIssueTypePayload = UpdateIssueIssueTypePayload__entity;
export type UpdateIssuePayload = UpdateIssuePayload__entity;
export type UpdateIssueTypeInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Color for the issue type */
  readonly color: Option<IssueTypeColor>;
  /** The description of the issue type */
  readonly description: Option<string>;
  /** Whether or not the issue type is enabled */
  readonly isEnabled: Option<boolean>;
  /** The ID of the issue type to update */
  readonly issueTypeId: string;
  /** The name of the issue type */
  readonly name: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateIssueTypeInput'];
};
export type UpdateIssueTypePayload = UpdateIssueTypePayload__entity;
export type UpdateLabelInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** A 6 character hex code, without the leading #, identifying the updated color of the label. */
  readonly color: Option<string>;
  /** A brief description of the label, such as its purpose. */
  readonly description: Option<string>;
  /** The Node ID of the label to be updated. */
  readonly id: string;
  /** The updated name of the label. */
  readonly name: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateLabelInput'];
};
export type UpdateLabelPayload = UpdateLabelPayload__entity;
export type UpdateNotificationRestrictionSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the owner on which to set the restrict notifications setting. */
  readonly ownerId: string;
  /** The value for the restrict notifications setting. */
  readonly settingValue: NotificationRestrictionSettingValue;
} & {
  readonly [nominal]: readonly ['UpdateNotificationRestrictionSettingInput'];
};
export type UpdateNotificationRestrictionSettingPayload =
  UpdateNotificationRestrictionSettingPayload__entity;
export type UpdateOrganizationAllowPrivateRepositoryForkingSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Enable forking of private repositories in the organization? */
  readonly forkingEnabled: boolean;
  /** The ID of the organization on which to set the allow private repository forking setting. */
  readonly organizationId: string;
} & {
  readonly [nominal]: readonly [
    'UpdateOrganizationAllowPrivateRepositoryForkingSettingInput',
  ];
};
export type UpdateOrganizationAllowPrivateRepositoryForkingSettingPayload =
  UpdateOrganizationAllowPrivateRepositoryForkingSettingPayload__entity;
export type UpdateOrganizationCopilotCodeReviewPolicyInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the organization whose policy to update. */
  readonly organizationId: string;
  /** The policy to set. */
  readonly state: OrganizationCopilotCodeReviewPolicyState;
} & {
  readonly [nominal]: readonly [
    'UpdateOrganizationCopilotCodeReviewPolicyInput',
  ];
};
export type UpdateOrganizationCopilotCodeReviewPolicyPayload =
  UpdateOrganizationCopilotCodeReviewPolicyPayload__entity;
export type UpdateOrganizationCopilotCodeReviewRunnerConfigurationInput = {
  /** Whether repositories can use their own runner configuration. When omitted, the current effective value is kept. */
  readonly allowRepositoryCustomization: Option<boolean>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the organization whose runner configuration to set. */
  readonly organizationId: string;
  /** The runner group for a labeled runner. */
  readonly runnerGroupName: Option<string>;
  /** The runner labels for a labeled runner. */
  readonly runnerLabels: Type1__Option;
  /** The type of runner. */
  readonly runnerType: CopilotCodeReviewRunnerType;
} & {
  readonly [nominal]: readonly [
    'UpdateOrganizationCopilotCodeReviewRunnerConfigurationInput',
  ];
};
export type UpdateOrganizationCopilotCodeReviewRunnerConfigurationPayload =
  UpdateOrganizationCopilotCodeReviewRunnerConfigurationPayload__entity;
export type UpdateOrganizationCopilotCodeReviewSettingsInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The default review effort for repositories that do not choose their own. INHERIT clears the organization's value. */
  readonly defaultReviewEffort: Option<
    OrganizationCopilotCodeReviewEffortSetting
  >;
  /** The ID of the organization whose settings to update. */
  readonly organizationId: string;
} & {
  readonly [nominal]: readonly [
    'UpdateOrganizationCopilotCodeReviewSettingsInput',
  ];
};
export type UpdateOrganizationCopilotCodeReviewSettingsPayload =
  UpdateOrganizationCopilotCodeReviewSettingsPayload__entity;
export type UpdateOrganizationWebCommitSignoffSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the organization on which to set the web commit signoff setting. */
  readonly organizationId: string;
  /** Enable signoff on web-based commits for repositories in the organization? */
  readonly webCommitSignoffRequired: boolean;
} & {
  readonly [nominal]: readonly [
    'UpdateOrganizationWebCommitSignoffSettingInput',
  ];
};
export type UpdateOrganizationWebCommitSignoffSettingPayload =
  UpdateOrganizationWebCommitSignoffSettingPayload__entity;
export type UpdateParameters = UpdateParameters__entity;
export type UpdateParametersInput = {
  /** Branch can pull changes from its upstream repository */
  readonly updateAllowsFetchAndMerge: boolean;
} & {
  readonly [nominal]: readonly ['UpdateParametersInput'];
};
export type UpdatePatreonSponsorabilityInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * Whether Patreon tiers should be shown on the GitHub Sponsors profile page,
   * allowing potential sponsors to make their payment through Patreon instead of GitHub.
   */
  readonly enablePatreonSponsorships: boolean;
  /**
   * The username of the organization with the GitHub Sponsors profile, if any.
   * Defaults to the GitHub Sponsors profile for the authenticated user if omitted.
   */
  readonly sponsorableLogin: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdatePatreonSponsorabilityInput'];
};
export type UpdatePatreonSponsorabilityPayload =
  UpdatePatreonSponsorabilityPayload__entity;
export type UpdateProjectCardInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Whether or not the ProjectCard should be archived */
  readonly isArchived: Option<boolean>;
  /** The note of ProjectCard. */
  readonly note: Option<string>;
  /** The ProjectCard ID to update. */
  readonly projectCardId: string;
} & {
  readonly [nominal]: readonly ['UpdateProjectCardInput'];
};
export type UpdateProjectCardPayload = UpdateProjectCardPayload__entity;
export type UpdateProjectColumnInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The name of project column. */
  readonly name: string;
  /** The ProjectColumn ID to update. */
  readonly projectColumnId: string;
} & {
  readonly [nominal]: readonly ['UpdateProjectColumnInput'];
};
export type UpdateProjectColumnPayload = UpdateProjectColumnPayload__entity;
export type UpdateProjectInput = {
  /** The description of project. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The name of project. */
  readonly name: Option<string>;
  /** The Project ID to update. */
  readonly projectId: string;
  /** Whether the project is public or not. */
  readonly public: Option<boolean>;
  /** Whether the project is open or closed. */
  readonly state: Option<ProjectState>;
} & {
  readonly [nominal]: readonly ['UpdateProjectInput'];
};
export type UpdateProjectPayload = UpdateProjectPayload__entity;
export type UpdateProjectV2CollaboratorsInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The collaborators to update. */
  readonly collaborators: ReadonlyArray<ProjectV2Collaborator>;
  /** The ID of the project to update the collaborators for. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['UpdateProjectV2CollaboratorsInput'];
};
export type UpdateProjectV2CollaboratorsPayload =
  UpdateProjectV2CollaboratorsPayload__entity;
export type UpdateProjectV2DraftIssueInput = {
  /** The IDs of the assignees of the draft issue. */
  readonly assigneeIds: Type1__Option;
  /** The body of the draft issue. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the draft issue to update. */
  readonly draftIssueId: string;
  /** The title of the draft issue. */
  readonly title: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateProjectV2DraftIssueInput'];
};
export type UpdateProjectV2DraftIssuePayload =
  UpdateProjectV2DraftIssuePayload__entity;
export type UpdateProjectV2FieldPayload = UpdateProjectV2FieldPayload__entity;
export type UpdateProjectV2Input = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Set the project to closed or open. */
  readonly closed: Option<boolean>;
  /** The ID of the Project to update. */
  readonly projectId: string;
  /** Set the project to public or private. */
  readonly public: Option<boolean>;
  /** Set the readme description of the project. */
  readonly readme: Option<string>;
  /** Set the short description of the project. */
  readonly shortDescription: Option<string>;
  /** Set the title of the project. */
  readonly title: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateProjectV2Input'];
};
export type UpdateProjectV2ItemFieldValuePayload =
  UpdateProjectV2ItemFieldValuePayload__entity;
export type UpdateProjectV2ItemPositionInput = {
  /** The ID of the item to position this item after. If omitted or set to null the item will be moved to top. */
  readonly afterId: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the item to be moved. */
  readonly itemId: string;
  /** The ID of the Project. */
  readonly projectId: string;
} & {
  readonly [nominal]: readonly ['UpdateProjectV2ItemPositionInput'];
};
export type UpdateProjectV2ItemPositionPayload =
  UpdateProjectV2ItemPositionPayload__entity;
export type UpdateProjectV2Payload = UpdateProjectV2Payload__entity;
export type UpdateProjectV2StatusUpdatePayload =
  UpdateProjectV2StatusUpdatePayload__entity;
export type UpdateProjectV2ViewInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The new configuration for the view. */
  readonly configuration: Option<ProjectV2ViewConfigurationInput>;
  /** The new filter for the view. */
  readonly filter: Option<string>;
  /** The new layout for the view. */
  readonly layout: Option<ProjectV2ViewLayout>;
  /** The new name for the view. */
  readonly name: Option<string>;
  /** The ID of the view to update. */
  readonly viewId: string;
} & {
  readonly [nominal]: readonly ['UpdateProjectV2ViewInput'];
};
export type UpdateProjectV2ViewPayload = UpdateProjectV2ViewPayload__entity;
export type UpdatePullRequestBranchPayload =
  UpdatePullRequestBranchPayload__entity;
export type UpdatePullRequestInput = {
  /** An array of Node IDs of users for this pull request. */
  readonly assigneeIds: Type1__Option;
  /**
   * The name of the branch you want your changes pulled into. This should be an existing branch
   * on the current repository.
   */
  readonly baseRefName: Option<string>;
  /** The contents of the pull request. */
  readonly body: Option<string>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** An array of Node IDs of labels for this pull request. */
  readonly labelIds: Type1__Option;
  /** Indicates whether maintainers can modify the pull request. */
  readonly maintainerCanModify: Option<boolean>;
  /** The Node ID of the milestone for this pull request. */
  readonly milestoneId: Option<string>;
  /** An array of Node IDs for projects associated with this pull request. */
  readonly projectIds: Type1__Option;
  /** The Node ID of the pull request. */
  readonly pullRequestId: string;
  /** The target state of the pull request. */
  readonly state: Option<PullRequestUpdateState>;
  /** The title of the pull request. */
  readonly title: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdatePullRequestInput'];
};
export type UpdatePullRequestPayload = UpdatePullRequestPayload__entity;
export type UpdatePullRequestReviewCommentInput = {
  /** The text of the comment. */
  readonly body: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the comment to modify. */
  readonly pullRequestReviewCommentId: string;
} & {
  readonly [nominal]: readonly ['UpdatePullRequestReviewCommentInput'];
};
export type UpdatePullRequestReviewCommentPayload =
  UpdatePullRequestReviewCommentPayload__entity;
export type UpdatePullRequestReviewInput = {
  /** The contents of the pull request review body. */
  readonly body: string;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the pull request review to modify. */
  readonly pullRequestReviewId: string;
} & {
  readonly [nominal]: readonly ['UpdatePullRequestReviewInput'];
};
export type UpdatePullRequestReviewPayload =
  UpdatePullRequestReviewPayload__entity;
export type UpdateRefPayload = UpdateRefPayload__entity;
export type UpdateRefsPayload = UpdateRefsPayload__entity;
export type UpdateRepositoryCopilotCodeReviewSettingsInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * Whether reviews can use public repository search. Can only be set when the
   * public repository search setting is available for the repository.
   */
  readonly crossRepoContextEnabled: Option<boolean>;
  /** Whether reviews use the repository's custom instructions. */
  readonly customInstructionsEnabled: Option<boolean>;
  /** Whether reviews can use MCP servers. */
  readonly mcpEnabled: Option<boolean>;
  /** The ID of the repository whose settings to update. */
  readonly repositoryId: string;
  /** The review effort for the repository. INHERIT clears the repository's value. */
  readonly reviewEffort: Option<RepositoryCopilotCodeReviewEffortSetting>;
  /** Which review comment severities Copilot code review leaves out. */
  readonly severityFilter: Option<CopilotCodeReviewSeverityFilter>;
} & {
  readonly [nominal]: readonly [
    'UpdateRepositoryCopilotCodeReviewSettingsInput',
  ];
};
export type UpdateRepositoryCopilotCodeReviewSettingsPayload =
  UpdateRepositoryCopilotCodeReviewSettingsPayload__entity;
export type UpdateRepositoryCustomPropertyInput = {
  /** The updated allowed values for the custom property. */
  readonly allowedValues: Type1__Option;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The updated default value for the custom property if the property is required. */
  readonly defaultValue: Option<string>;
  /** The updated description of the custom property. */
  readonly description: Option<string>;
  /** The regex pattern that the value of the custom property must match, if the `value_type` is `string`. */
  readonly regex: Option<string>;
  /** The global relay id of the source of the custom property. */
  readonly repositoryCustomPropertyId: string;
  /** Whether this repository custom property requires explicit values. */
  readonly requireExplicitValues: Option<boolean>;
  /** Whether the updated custom property is required. */
  readonly required: Option<boolean>;
  /** The updated actors who can edit the values of the custom property. */
  readonly valuesEditableBy: Option<RepositoryCustomPropertyValuesEditableBy>;
} & {
  readonly [nominal]: readonly ['UpdateRepositoryCustomPropertyInput'];
};
export type UpdateRepositoryCustomPropertyPayload =
  UpdateRepositoryCustomPropertyPayload__entity;
export type UpdateRepositoryPayload = UpdateRepositoryPayload__entity;
export type UpdateRepositoryRulesetPayload =
  UpdateRepositoryRulesetPayload__entity;
export type UpdateRepositoryWebCommitSignoffSettingInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the repository to update. */
  readonly repositoryId: string;
  /** Indicates if the repository should require signoff on web-based commits. */
  readonly webCommitSignoffRequired: boolean;
} & {
  readonly [nominal]: readonly ['UpdateRepositoryWebCommitSignoffSettingInput'];
};
export type UpdateRepositoryWebCommitSignoffSettingPayload =
  UpdateRepositoryWebCommitSignoffSettingPayload__entity;
export type UpdateSponsorshipPreferencesInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /**
   * Specify whether others should be able to see that the sponsor is sponsoring
   * the sponsorable. Public visibility still does not reveal which tier is used.
   */
  readonly privacyLevel: Option<SponsorshipPrivacy>;
  /** Whether the sponsor should receive email updates from the sponsorable. */
  readonly receiveEmails: Option<boolean>;
  /**
   * The ID of the user or organization who is acting as the sponsor, paying for
   * the sponsorship. Required if sponsorLogin is not given.
   */
  readonly sponsorId: Option<string>;
  /**
   * The username of the user or organization who is acting as the sponsor, paying
   * for the sponsorship. Required if sponsorId is not given.
   */
  readonly sponsorLogin: Option<string>;
  /** The ID of the user or organization who is receiving the sponsorship. Required if sponsorableLogin is not given. */
  readonly sponsorableId: Option<string>;
  /** The username of the user or organization who is receiving the sponsorship. Required if sponsorableId is not given. */
  readonly sponsorableLogin: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateSponsorshipPreferencesInput'];
};
export type UpdateSponsorshipPreferencesPayload =
  UpdateSponsorshipPreferencesPayload__entity;
export type UpdateSubscriptionInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The new state of the subscription. */
  readonly state: SubscriptionState;
  /** The Node ID of the subscribable object to modify. */
  readonly subscribableId: string;
} & {
  readonly [nominal]: readonly ['UpdateSubscriptionInput'];
};
export type UpdateSubscriptionPayload = UpdateSubscriptionPayload__entity;
export type UpdateTeamReviewAssignmentInput = {
  /** The algorithm to use for review assignment */
  readonly algorithm: Option<TeamReviewAssignmentAlgorithm>;
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Count any members whose review has already been requested against the required number of members assigned to review */
  readonly countMembersAlreadyRequested: Option<boolean>;
  /** Turn on or off review assignment */
  readonly enabled: boolean;
  /** An array of team member IDs to exclude */
  readonly excludedTeamMemberIds: Type1__Option;
  /** The Node ID of the team to update review assignments of */
  readonly id: string;
  /** Include the members of any child teams when assigning */
  readonly includeChildTeamMembers: Option<boolean>;
  /** Notify the entire team of the PR if it is delegated */
  readonly notifyTeam: Option<boolean>;
  /** Remove the team review request when assigning */
  readonly removeTeamRequest: Option<boolean>;
  /** The number of team members to assign */
  readonly teamMemberCount: Option<number>;
} & {
  readonly [nominal]: readonly ['UpdateTeamReviewAssignmentInput'];
};
export type UpdateTeamReviewAssignmentPayload =
  UpdateTeamReviewAssignmentPayload__entity;
export type UpdateTeamsRepositoryInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** Permission that should be granted to the teams. */
  readonly permission: RepositoryPermission;
  /** Repository ID being granted access to. */
  readonly repositoryId: string;
  /** A list of teams being granted access. Limit: 10 */
  readonly teamIds: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['UpdateTeamsRepositoryInput'];
};
export type UpdateTeamsRepositoryPayload = UpdateTeamsRepositoryPayload__entity;
export type UpdateTopicsInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The Node ID of the repository. */
  readonly repositoryId: string;
  /** An array of topic names. */
  readonly topicNames: ReadonlyArray<string>;
} & {
  readonly [nominal]: readonly ['UpdateTopicsInput'];
};
export type UpdateTopicsPayload = UpdateTopicsPayload__entity;
export type UpdateUserListInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** A description of the list */
  readonly description: Option<string>;
  /** Whether or not the list is private */
  readonly isPrivate: Option<boolean>;
  /** The ID of the list to update. */
  readonly listId: string;
  /** The name of the list */
  readonly name: Option<string>;
} & {
  readonly [nominal]: readonly ['UpdateUserListInput'];
};
export type UpdateUserListPayload = UpdateUserListPayload__entity;
export type UpdateUserListsForItemInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The item to add to the list */
  readonly itemId: string;
  /** The lists to which this item should belong */
  readonly listIds: ReadonlyArray<string>;
  /** The suggested lists to create and add this item to */
  readonly suggestedListIds: Type1__Option;
} & {
  readonly [nominal]: readonly ['UpdateUserListsForItemInput'];
};
export type UpdateUserListsForItemPayload =
  UpdateUserListsForItemPayload__entity;
export type User = {
  /** The Node ID of the User object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['User'];
};
export type UserBlockDuration = {
  readonly kind: 'UserBlockDuration.ONE_DAY';
  readonly value: null;
} | {
  readonly kind: 'UserBlockDuration.ONE_MONTH';
  readonly value: null;
} | {
  readonly kind: 'UserBlockDuration.ONE_WEEK';
  readonly value: null;
} | {
  readonly kind: 'UserBlockDuration.PERMANENT';
  readonly value: null;
} | {
  readonly kind: 'UserBlockDuration.THREE_DAYS';
  readonly value: null;
};
export type UserBlockedEvent = {
  /** The Node ID of the UserBlockedEvent object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UserBlockedEvent'];
};
export type UserConnection = UserConnection__entity;
export type UserContentEdit = {
  /** The Node ID of the UserContentEdit object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UserContentEdit'];
};
export type UserContentEditConnection = UserContentEditConnection__entity;
export type UserContentEditEdge = UserContentEditEdge__entity;
export type UserEdge = UserEdge__entity;
export type UserEmailMetadata = UserEmailMetadata__entity;
export type UserList = {
  /** The Node ID of the UserList object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UserList'];
};
export type UserListConnection = UserListConnection__entity;
export type UserListEdge = UserListEdge__entity;
export type UserListItemsConnection = UserListItemsConnection__entity;
export type UserListItemsEdge = UserListItemsEdge__entity;
export type UserListSuggestion = UserListSuggestion__entity;
export type UserNamespaceRepository = {
  /** The Node ID of the UserNamespaceRepository object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UserNamespaceRepository'];
};
export type UserNamespaceRepositoryConnection =
  UserNamespaceRepositoryConnection__entity;
export type UserNamespaceRepositoryEdge = UserNamespaceRepositoryEdge__entity;
export type UserStatus = {
  /** The Node ID of the UserStatus object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['UserStatus'];
};
export type UserStatusConnection = UserStatusConnection__entity;
export type UserStatusEdge = UserStatusEdge__entity;
export type UserStatusOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order user statuses by. */
  readonly field: UserStatusOrderField;
} & {
  readonly [nominal]: readonly ['UserStatusOrder'];
};
export type UserStatusOrderField = {
  readonly kind: 'UserStatusOrderField.UPDATED_AT';
  readonly value: null;
};
export type UserViewType = {
  readonly kind: 'UserViewType.PRIVATE';
  readonly value: null;
} | {
  readonly kind: 'UserViewType.PUBLIC';
  readonly value: null;
};
export type VerifiableDomain = {
  /** The Node ID of the VerifiableDomain object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['VerifiableDomain'];
};
export type VerifiableDomainConnection = VerifiableDomainConnection__entity;
export type VerifiableDomainEdge = VerifiableDomainEdge__entity;
export type VerifiableDomainOrder = {
  /** The ordering direction. */
  readonly direction: OrderDirection;
  /** The field to order verifiable domains by. */
  readonly field: VerifiableDomainOrderField;
} & {
  readonly [nominal]: readonly ['VerifiableDomainOrder'];
};
export type VerifiableDomainOrderField = {
  readonly kind: 'VerifiableDomainOrderField.CREATED_AT';
  readonly value: null;
} | {
  readonly kind: 'VerifiableDomainOrderField.DOMAIN';
  readonly value: null;
};
export type VerifyVerifiableDomainInput = {
  /** A unique identifier for the client performing the mutation. */
  readonly clientMutationId: Option<string>;
  /** The ID of the verifiable domain to verify. */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['VerifyVerifiableDomainInput'];
};
export type VerifyVerifiableDomainPayload =
  VerifyVerifiableDomainPayload__entity;
export type ViewerHovercardContext = ViewerHovercardContext__entity;
export type Workflow = {
  /** The Node ID of the Workflow object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Workflow'];
};
export type WorkflowFileReference = WorkflowFileReference__entity;
export type WorkflowFileReferenceInput = {
  /** The path to the workflow file */
  readonly path: string;
  /** The ref (branch or tag) of the workflow file to use */
  readonly ref: Option<string>;
  /** The ID of the repository where the workflow is defined */
  readonly repositoryId: number;
  /** The commit SHA of the workflow file to use */
  readonly sha: Option<string>;
} & {
  readonly [nominal]: readonly ['WorkflowFileReferenceInput'];
};
export type WorkflowRun = {
  /** The Node ID of the WorkflowRun object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['WorkflowRun'];
};
export type WorkflowRunConnection = WorkflowRunConnection__entity;
export type WorkflowRunEdge = WorkflowRunEdge__entity;
export type WorkflowRunFile = {
  /** The Node ID of the WorkflowRunFile object */
  readonly id: string;
} & {
  readonly [nominal]: readonly ['WorkflowRunFile'];
};
export type WorkflowRunOrder = {
  /** The direction in which to order workflow runs by the specified field. */
  readonly direction: OrderDirection;
  /** The field by which to order workflows. */
  readonly field: WorkflowRunOrderField;
} & {
  readonly [nominal]: readonly ['WorkflowRunOrder'];
};
export type WorkflowRunOrderField = {
  readonly kind: 'WorkflowRunOrderField.CREATED_AT';
  readonly value: null;
};
export type WorkflowState = {
  readonly kind: 'WorkflowState.ACTIVE';
  readonly value: null;
} | {
  readonly kind: 'WorkflowState.DELETED';
  readonly value: null;
} | {
  readonly kind: 'WorkflowState.DISABLED_FORK';
  readonly value: null;
} | {
  readonly kind: 'WorkflowState.DISABLED_INACTIVITY';
  readonly value: null;
} | {
  readonly kind: 'WorkflowState.DISABLED_MANUALLY';
  readonly value: null;
};
export type WorkflowsParameters = WorkflowsParameters__entity;
export type WorkflowsParametersInput = {
  /** Allow repositories and branches to be created if a check would otherwise prohibit it. */
  readonly doNotEnforceOnCreate: Option<boolean>;
  /** Workflows that must pass for this rule to pass. */
  readonly workflows: ReadonlyArray<WorkflowFileReferenceInput>;
} & {
  readonly [nominal]: readonly ['WorkflowsParametersInput'];
};
