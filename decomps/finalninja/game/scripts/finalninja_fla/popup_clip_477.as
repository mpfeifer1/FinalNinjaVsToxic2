package finalninja_fla
{
   import com.nitrome.game.ContinueEndButton;
   import com.nitrome.game.NextLevelButton;
   import com.nitrome.game.Score;
   import com.nitrome.game.ScoreTicker;
   import com.nitrome.game.SubmitScoreButton;
   import com.nitrome.game.TryAgainButton;
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1896")]
   public dynamic class popup_clip_477 extends MovieClip
   {
      
      public var submit_score_button:SubmitScoreButton;
      
      public var continue_end_button:ContinueEndButton;
      
      public var try_again_button:TryAgainButton;
      
      public var next_level_button:NextLevelButton;
      
      public var ticker_score:ScoreTicker;
      
      public function popup_clip_477()
      {
         super();
         addFrameScript(0,this.frame1,1,this.frame2,15,this.frame16,29,this.frame30,45,this.frame46,60,this.frame61);
      }
      
      internal function frame16() : *
      {
         if(Score.value == 0)
         {
            this.submit_score_button.visible = false;
         }
         else
         {
            this.submit_score_button.visible = true;
         }
         this.ticker_score.startCount(Score.value,1000);
         stop();
      }
      
      internal function frame1() : *
      {
         stop();
      }
      
      internal function frame2() : *
      {
         stop();
      }
      
      internal function frame61() : *
      {
         stop();
      }
      
      internal function frame46() : *
      {
         stop();
      }
      
      internal function frame30() : *
      {
         stop();
      }
   }
}

