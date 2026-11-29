package com.nitrome.highscore
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.events.IOErrorEvent;
   import flash.net.URLLoader;
   import flash.net.URLLoaderDataFormat;
   import flash.net.URLRequest;
   import flash.net.URLRequestMethod;
   import flash.net.URLVariables;
   
   public class HighScoreBoard extends MovieClip
   {
      
      private var loaded:Boolean;
      
      private var scores_vars:URLVariables;
      
      private var score_lines:Array;
      
      public var _prev_arrow:PrevArrow;
      
      public var _score_line_10:ScoreLine;
      
      private var saved_min_rank:int;
      
      private var _zero_fill:Boolean = false;
      
      private var next_arrow:ArrowButton;
      
      public const MAX_DIGITS:int = 8;
      
      public const NUM_LINES:int = 10;
      
      private const MAX_RANK:int = 100;
      
      public var loading_text:MovieClip;
      
      public var _score_line_1:ScoreLine;
      
      public var _score_line_2:ScoreLine;
      
      public var _score_line_3:ScoreLine;
      
      public var _score_line_4:ScoreLine;
      
      public var _score_line_5:ScoreLine;
      
      public var _score_line_6:ScoreLine;
      
      public var _score_line_7:ScoreLine;
      
      public var _score_line_8:ScoreLine;
      
      public var _score_line_9:ScoreLine;
      
      public var _next_arrow:NextArrow;
      
      private var scores_loader:URLLoader;
      
      private var scores_request:URLRequest;
      
      private var prev_arrow:ArrowButton;
      
      public function HighScoreBoard()
      {
         var _loc1_:int = 0;
         super();
         this.score_lines = new Array(this.NUM_LINES);
         if(NitromeGame.isAtURL(NitromeGame.NITROME))
         {
            _loc1_ = 0;
            while(_loc1_ < this.score_lines.length)
            {
               this.score_lines[_loc1_] = getChildByName("_score_line_" + (_loc1_ + 1)) as HighScoreLine;
               _loc1_++;
            }
            this.prev_arrow = getChildByName("_prev_arrow") as ArrowButton;
            this.next_arrow = getChildByName("_next_arrow") as ArrowButton;
            this.loaded = false;
            addEventListener(Event.ADDED_TO_STAGE,this.init,false,0,true);
            addEventListener(Event.ENTER_FRAME,this.loadText,false,0,true);
         }
         else
         {
            gotoAndStop("hide");
         }
      }
      
      private function init(param1:Event) : void
      {
         this.loadHighScores(1);
         param1.target.removeEventListener(Event.ADDED_TO_STAGE,this.init);
      }
      
      public function shiftScoresPrev() : void
      {
         var _loc1_:int = this.saved_min_rank - 10;
         if(_loc1_ < 1)
         {
            _loc1_ = 1;
         }
         this.loadHighScores(_loc1_);
      }
      
      private function retrieveSuccessful(param1:Event) : void
      {
         var _loc2_:String = param1.target.data.result;
         this.displayHighScores(_loc2_);
         this.loaded = true;
      }
      
      private function retrieveFailed(param1:IOErrorEvent) : void
      {
         trace("Retrieve scores failed: " + param1.text);
      }
      
      public function displayHighScoresMTV(param1:Array) : void
      {
         var _loc2_:int = 0;
         var _loc3_:String = null;
         var _loc4_:String = null;
         if(param1.length > 0)
         {
            _loc2_ = 0;
            while(_loc2_ <= 9)
            {
               _loc3_ = String(param1[_loc2_].user_name);
               _loc4_ = String(param1[_loc2_].score);
               if(_loc3_ == "" || _loc3_ == null)
               {
                  this.score_lines[_loc2_].hide();
                  this.next_arrow.hide();
               }
               else
               {
                  this.score_lines[_loc2_].displayData(this.saved_min_rank + _loc2_,_loc3_,_loc4_);
               }
               _loc2_++;
            }
         }
         else
         {
            trace("no leaderboard data");
         }
      }
      
      public function get zero_fill() : Boolean
      {
         return this._zero_fill;
      }
      
      private function loadText(param1:Event) : void
      {
         if(this.loaded && this.loading_text.alpha > 0)
         {
            this.loading_text.alpha -= 0.1;
         }
         else if(this.loaded && this.loading_text.alpha <= 0)
         {
            param1.target.removeEventListener(Event.ENTER_FRAME,this.loadText);
         }
      }
      
      public function displayHighScores(param1:String) : void
      {
         var _loc2_:int = 0;
         var _loc3_:Object = null;
         if(param1 != "0")
         {
            _loc2_ = 0;
            while(_loc2_ < this.score_lines.length)
            {
               _loc3_ = NitromeGame.getHighScoreLine(param1,_loc2_ + 1);
               if(_loc3_ == null)
               {
                  this.score_lines[_loc2_].hide();
               }
               else
               {
                  this.score_lines[_loc2_].displayData(this.saved_min_rank + _loc2_,_loc3_.username,_loc3_.score);
               }
               _loc2_++;
            }
            if(NitromeGame.displayNextButton(param1))
            {
               this.next_arrow.show();
            }
            else
            {
               this.next_arrow.hide();
            }
            if(NitromeGame.displayPreviousButton(param1))
            {
               this.prev_arrow.show();
            }
            else
            {
               this.prev_arrow.hide();
            }
         }
      }
      
      public function shiftScoresNext() : void
      {
         var _loc1_:int = this.saved_min_rank + 10;
         this.loadHighScores(_loc1_);
      }
      
      public function loadHighScores(param1:int) : void
      {
         this.saved_min_rank = param1;
         this.scores_loader = new URLLoader();
         this.scores_vars = new URLVariables();
         this.scores_request = new URLRequest(NitromeGame.RETRIEVE_URL);
         this.scores_request.method = URLRequestMethod.POST;
         this.scores_request.data = this.scores_vars;
         this.scores_loader.dataFormat = URLLoaderDataFormat.VARIABLES;
         this.scores_loader.addEventListener(Event.COMPLETE,this.retrieveSuccessful);
         this.scores_loader.addEventListener(IOErrorEvent.IO_ERROR,this.retrieveFailed);
         this.scores_vars.min_rank = String(param1);
         this.scores_vars.game_name = NitromeGame.game_id;
         this.scores_vars.time_based = NitromeGame.time_based ? "1" : "0";
         this.scores_loader.load(this.scores_request);
      }
      
      public function set zero_fill(param1:Boolean) : void
      {
         this._zero_fill = param1;
      }
   }
}

